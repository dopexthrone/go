//! Local MCP lifecycle boundary for Codex-native `/goal` interaction.

use blueprint_domain::{
    GoalId, GoalProposal, GoalSource, SemanticCandidate, TermId, TermRef, TermVersion,
};
use blueprint_engine::{
    EngineError, answer_goal_question, canonical_goal_interaction_bytes, compile_goal_proposal,
};
use blueprint_source::{
    SourceError, initialize_project, load_project, replace_goal, write_goal, write_goal_compilation,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use std::path::Path;
use thiserror::Error;

const MCP_PROTOCOL_VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26"];
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Frozen M2 compiler identity used by the historical goal lifecycle.
const M2_COMPILER_VERSION: &str = "0.3.0";

/// Errors at the local MCP process boundary.
#[derive(Debug, Error)]
pub enum McpError {
    /// Standard input/output failed.
    #[error("stdio failed: {0}")]
    Io(#[from] io::Error),
}

#[derive(Debug, Deserialize)]
struct RpcRequest {
    jsonrpc: String,
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct InitializeParams {
    #[serde(rename = "protocolVersion")]
    protocol_version: String,
}

#[derive(Debug, Deserialize)]
struct ToolCallParams {
    name: String,
    #[serde(default)]
    arguments: Value,
}

#[derive(Debug, Deserialize)]
struct CandidateInput {
    phrase: String,
    blocking: bool,
    #[serde(default)]
    term_id: Option<String>,
    #[serde(default)]
    term_version: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct GoalProposalInput {
    id: String,
    version: u32,
    title: String,
    outcome: String,
    #[serde(default)]
    candidates: Vec<CandidateInput>,
    #[serde(default)]
    proof_obligations: Vec<String>,
    #[serde(default)]
    evidence_requirements: Vec<String>,
    #[serde(default)]
    failure_states: Vec<String>,
    #[serde(default)]
    counterexamples: Vec<String>,
    #[serde(default)]
    assumptions: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct GoalRefInput {
    id: String,
    version: u32,
}

#[derive(Debug, Deserialize)]
struct AnswerInput {
    id: String,
    version: u32,
    phrase: String,
    term_id: String,
    term_version: u32,
}

/// Serves newline-delimited JSON-RPC MCP messages until standard input closes.
pub fn serve_stdio(root: &Path) -> Result<(), McpError> {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    serve_reader(root, &mut reader, &mut writer)
}

/// Testable stdio server loop over caller-provided readers and writers.
pub fn serve_reader<R: BufRead, W: Write>(
    root: &Path,
    reader: &mut R,
    writer: &mut W,
) -> Result<(), McpError> {
    let mut phase = SessionPhase::PreInit;
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Ok(());
        }
        if line.trim().is_empty() {
            continue;
        }
        let request = match serde_json::from_str::<RpcRequest>(&line) {
            Ok(request) => request,
            Err(error) => {
                write_response(
                    writer,
                    json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": {"code": -32700, "message": error.to_string()}
                    }),
                )?;
                continue;
            }
        };
        if request.jsonrpc != "2.0" {
            if let Some(id) = request.id {
                write_response(writer, protocol_error(id, -32600, "jsonrpc must be `2.0`"))?;
            }
            continue;
        }
        let response = dispatch(root, request, &mut phase);
        if let Some(response) = response {
            write_response(writer, response)?;
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SessionPhase {
    PreInit,
    Negotiated,
    Ready,
}

fn dispatch(root: &Path, request: RpcRequest, phase: &mut SessionPhase) -> Option<Value> {
    let id = request.id.clone();
    match request.method.as_str() {
        "initialize" => {
            let id = id?;
            let params = request.params.unwrap_or_else(|| json!({}));
            let Ok(params) = serde_json::from_value::<InitializeParams>(params) else {
                return Some(protocol_error(
                    id,
                    -32602,
                    "initialize parameters are invalid",
                ));
            };
            if !MCP_PROTOCOL_VERSIONS.contains(&params.protocol_version.as_str()) {
                return Some(protocol_error(
                    id,
                    -32602,
                    "unsupported MCP protocol version",
                ));
            }
            *phase = SessionPhase::Negotiated;
            Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": params.protocol_version,
                    "capabilities": {"tools": {"listChanged": false}},
                    "serverInfo": {"name": "blueprint-mcp", "version": SERVER_VERSION},
                    "instructions": "Use typed Blueprint lifecycle tools; do not write .blueprint files directly."
                }
            }))
        }
        "notifications/initialized" => {
            if *phase == SessionPhase::Negotiated {
                *phase = SessionPhase::Ready;
            }
            None
        }
        "ping" => id.map(|id| json!({"jsonrpc":"2.0", "id":id, "result":{}})),
        "tools/list" => {
            let id = id?;
            if *phase != SessionPhase::Ready {
                return Some(protocol_error(id, -32002, "server is not ready"));
            }
            Some(json!({"jsonrpc":"2.0", "id":id, "result":{"tools":tool_definitions()}}))
        }
        "tools/call" => {
            let id = id?;
            if *phase != SessionPhase::Ready {
                return Some(protocol_error(id, -32002, "server is not ready"));
            }
            let params = request.params.unwrap_or_else(|| json!({}));
            let result = serde_json::from_value::<ToolCallParams>(params)
                .map_err(|error| ToolError::InvalidArguments(error.to_string()))
                .and_then(|params| call_tool(root, &params.name, params.arguments));
            Some(json!({"jsonrpc":"2.0", "id":id, "result":tool_result(result)}))
        }
        "shutdown" => id.map(|id| json!({"jsonrpc":"2.0", "id":id, "result":Value::Null})),
        _ => id.map(|id| protocol_error(id, -32601, "method not found")),
    }
}

#[derive(Debug, Error)]
enum ToolError {
    #[error("invalid tool arguments: {0}")]
    InvalidArguments(String),
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error("unknown tool `{0}`")]
    UnknownTool(String),
    #[error("invalid exact term reference `{0}`")]
    InvalidTermReference(String),
    #[error("invalid exact goal reference `{0}`")]
    InvalidGoalReference(String),
}

fn call_tool(root: &Path, name: &str, arguments: Value) -> Result<Value, ToolError> {
    match name {
        "blueprint_create_goal" => create_goal(root, arguments),
        "blueprint_compile_goal" => compile_goal(root, arguments),
        "blueprint_get_blocking_questions" => get_questions(root, arguments),
        "blueprint_answer_question" => answer_question(root, arguments),
        "blueprint_status" => status(root),
        _ => Err(ToolError::UnknownTool(name.to_owned())),
    }
}

fn create_goal(root: &Path, arguments: Value) -> Result<Value, ToolError> {
    initialize_project(root)?;
    let input: GoalProposalInput = serde_json::from_value(arguments)
        .map_err(|error| ToolError::InvalidArguments(error.to_string()))?;
    let proposal = proposal_from_input(input)?;
    let project = load_project(root)?;
    let artifact = compile_goal_proposal(project, proposal, M2_COMPILER_VERSION)?;
    let goal_path = write_goal(root, &artifact.goal_source)?;
    let compilation_bytes = canonical_goal_interaction_bytes(&artifact)?;
    let compilation_path = write_goal_compilation(root, &artifact.goal_source, &compilation_bytes)?;
    Ok(json!({
        "artifact": artifact,
        "goal_source": relative_path(root, goal_path),
        "compilation_source": relative_path(root, compilation_path),
    }))
}

fn compile_goal(root: &Path, arguments: Value) -> Result<Value, ToolError> {
    let input: GoalRefInput = serde_json::from_value(arguments)
        .map_err(|error| ToolError::InvalidArguments(error.to_string()))?;
    let goal_id = parse_goal_id(&input.id, input.version)?;
    let goal_version = TermVersion::new(input.version)
        .map_err(|_| ToolError::InvalidGoalReference(input.id.clone()))?;
    let project = load_project(root)?;
    let Some(index) = project
        .goals
        .iter()
        .position(|goal| goal.id == goal_id && goal.version == goal_version)
    else {
        return Err(ToolError::Engine(EngineError::GoalNotFound {
            id: goal_id,
            version: goal_version,
        }));
    };
    let goal = project.goals[index].clone();
    let mut remaining = project;
    remaining.goals.remove(index);
    let artifact =
        compile_goal_proposal(remaining, proposal_from_goal(&goal), M2_COMPILER_VERSION)?;
    let bytes = canonical_goal_interaction_bytes(&artifact)?;
    let compilation_path = write_goal_compilation(root, &artifact.goal_source, &bytes)?;
    Ok(json!({
        "artifact": artifact,
        "compilation_source": relative_path(root, compilation_path),
    }))
}

fn get_questions(root: &Path, arguments: Value) -> Result<Value, ToolError> {
    let result = compile_goal(root, arguments)?;
    let questions = result
        .get("artifact")
        .and_then(|artifact| artifact.get("blocking_questions"))
        .cloned()
        .unwrap_or_else(|| json!([]));
    Ok(json!({"blocking_questions": questions}))
}

fn answer_question(root: &Path, arguments: Value) -> Result<Value, ToolError> {
    let input: AnswerInput = serde_json::from_value(arguments)
        .map_err(|error| ToolError::InvalidArguments(error.to_string()))?;
    let goal_id = GoalId::new(input.id.clone())
        .map_err(|_| ToolError::InvalidGoalReference(format!("{}@{}", input.id, input.version)))?;
    let goal_version = TermVersion::new(input.version)
        .map_err(|_| ToolError::InvalidGoalReference(format!("{}@{}", input.id, input.version)))?;
    let term_id = TermId::new(input.term_id.clone())
        .map_err(|_| ToolError::InvalidTermReference(input.term_id.clone()))?;
    let term_version = TermVersion::new(input.term_version)
        .map_err(|_| ToolError::InvalidTermReference(input.term_id.clone()))?;
    let project = load_project(root)?;
    let artifact = answer_goal_question(
        project,
        goal_id,
        goal_version,
        &input.phrase,
        TermRef {
            id: term_id,
            version: term_version,
        },
        M2_COMPILER_VERSION,
    )?;
    let goal_path = replace_goal(root, &artifact.goal_source)?;
    let bytes = canonical_goal_interaction_bytes(&artifact)?;
    let compilation_path = write_goal_compilation(root, &artifact.goal_source, &bytes)?;
    Ok(json!({
        "artifact": artifact,
        "goal_source": relative_path(root, goal_path),
        "compilation_source": relative_path(root, compilation_path),
    }))
}

fn status(root: &Path) -> Result<Value, ToolError> {
    let project = load_project(root)?;
    Ok(json!({
        "compiler_version": M2_COMPILER_VERSION,
        "term_count": project.terms.len(),
        "goal_count": project.goals.len(),
        "goals": project.goals.iter().map(|goal| json!({"id":goal.id,"version":goal.version})).collect::<Vec<_>>(),
        "code_generation": false,
    }))
}

fn proposal_from_input(input: GoalProposalInput) -> Result<GoalProposal, ToolError> {
    let id = GoalId::new(input.id)
        .map_err(|_| ToolError::InvalidGoalReference("goal id is invalid".to_owned()))?;
    let version = TermVersion::new(input.version)
        .map_err(|_| ToolError::InvalidGoalReference("goal version is invalid".to_owned()))?;
    let candidates = input
        .candidates
        .into_iter()
        .map(|candidate| {
            let term = match (candidate.term_id, candidate.term_version) {
                (None, None) => None,
                (Some(id), Some(version)) => Some(TermRef {
                    id: TermId::new(id).map_err(|_| {
                        ToolError::InvalidTermReference("candidate term".to_owned())
                    })?,
                    version: TermVersion::new(version).map_err(|_| {
                        ToolError::InvalidTermReference("candidate term".to_owned())
                    })?,
                }),
                _ => {
                    return Err(ToolError::InvalidArguments(
                        "candidate term_id and term_version must be supplied together".to_owned(),
                    ));
                }
            };
            Ok(SemanticCandidate {
                phrase: candidate.phrase,
                blocking: candidate.blocking,
                term,
            })
        })
        .collect::<Result<Vec<_>, ToolError>>()?;
    Ok(GoalProposal {
        id,
        version,
        title: input.title,
        outcome: input.outcome,
        candidates,
        proof_obligations: input.proof_obligations,
        evidence_requirements: input.evidence_requirements,
        failure_states: input.failure_states,
        counterexamples: input.counterexamples,
        assumptions: input.assumptions,
    })
}

fn proposal_from_goal(goal: &GoalSource) -> GoalProposal {
    GoalProposal {
        id: goal.id.clone(),
        version: goal.version,
        title: goal.title.clone(),
        outcome: goal.outcome.clone(),
        candidates: goal
            .decision_phrases
            .iter()
            .map(|phrase| SemanticCandidate {
                phrase: phrase.phrase.clone(),
                blocking: phrase.blocking,
                term: phrase.term.clone(),
            })
            .collect(),
        proof_obligations: Vec::new(),
        evidence_requirements: Vec::new(),
        failure_states: Vec::new(),
        counterexamples: Vec::new(),
        assumptions: Vec::new(),
    }
}

fn parse_goal_id(value: &str, _version: u32) -> Result<GoalId, ToolError> {
    GoalId::new(value.to_owned()).map_err(|_| ToolError::InvalidGoalReference(value.to_owned()))
}

fn relative_path(root: &Path, path: std::path::PathBuf) -> String {
    let relative = match path.strip_prefix(root) {
        Ok(relative) => relative,
        Err(_) => path.as_path(),
    };
    relative.to_string_lossy().replace('\\', "/")
}

fn tool_result(result: Result<Value, ToolError>) -> Value {
    match result {
        Ok(value) => {
            let text = match serde_json::to_string(&value) {
                Ok(text) => text,
                Err(_) => "{}".to_owned(),
            };
            json!({
                "content": [{"type":"text", "text": text}],
                "structuredContent": value,
                "isError": false,
            })
        }
        Err(error) => {
            let message = error.to_string();
            json!({
                "content": [{"type":"text", "text": message}],
                "structuredContent": {"error": message},
                "isError": true,
            })
        }
    }
}

fn write_response<W: Write>(writer: &mut W, response: Value) -> Result<(), McpError> {
    serde_json::to_writer(&mut *writer, &response)
        .map_err(|error| io::Error::other(error.to_string()))?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    Ok(())
}

fn protocol_error(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0", "id":id, "error":{"code":code,"message":message}})
}

fn tool_definitions() -> Vec<Value> {
    vec![
        tool_definition(
            "blueprint_create_goal",
            "Create and deterministically compile a typed goal proposal.",
            goal_proposal_schema(),
        ),
        tool_definition(
            "blueprint_compile_goal",
            "Compile one existing goal without writing it.",
            goal_ref_schema(),
        ),
        tool_definition(
            "blueprint_get_blocking_questions",
            "Return only deterministic questions capable of changing this goal.",
            goal_ref_schema(),
        ),
        tool_definition(
            "blueprint_answer_question",
            "Answer one unresolved goal phrase with an exact registered term.",
            answer_schema(),
        ),
        tool_definition(
            "blueprint_status",
            "Return read-only compiler and goal status.",
            json!({"type":"object","additionalProperties":false}),
        ),
    ]
}

fn tool_definition(name: &str, description: &str, input_schema: Value) -> Value {
    json!({"name":name,"description":description,"inputSchema":input_schema})
}

fn goal_proposal_schema() -> Value {
    json!({
        "type":"object",
        "additionalProperties":false,
        "required":["id","version","title","outcome"],
        "properties":{
            "id":{"type":"string"},"version":{"type":"integer","minimum":1},
            "title":{"type":"string"},"outcome":{"type":"string"},
            "candidates":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["phrase","blocking"],"properties":{"phrase":{"type":"string"},"blocking":{"type":"boolean"},"term_id":{"type":"string"},"term_version":{"type":"integer","minimum":1}}}},
            "proof_obligations":{"type":"array","items":{"type":"string"}},"evidence_requirements":{"type":"array","items":{"type":"string"}},"failure_states":{"type":"array","items":{"type":"string"}},"counterexamples":{"type":"array","items":{"type":"string"}},"assumptions":{"type":"array","items":{"type":"string"}}
        }
    })
}

fn goal_ref_schema() -> Value {
    json!({"type":"object","additionalProperties":false,"required":["id","version"],"properties":{"id":{"type":"string"},"version":{"type":"integer","minimum":1}}})
}

fn answer_schema() -> Value {
    json!({"type":"object","additionalProperties":false,"required":["id","version","phrase","term_id","term_version"],"properties":{"id":{"type":"string"},"version":{"type":"integer","minimum":1},"phrase":{"type":"string"},"term_id":{"type":"string"},"term_version":{"type":"integer","minimum":1}}})
}
