+++
id = "blueprint.evaluation.m1-mutation-restoration"
version = 1
kind = "evaluation"
status = "current"
+++

# Evaluate mutation and restoration

An isolated repository-copy test records the pre-change artifacts, mutates one upstream term, checks the exact cone and stale gate, restores the bytes, and compares both restored artifacts byte for byte.
