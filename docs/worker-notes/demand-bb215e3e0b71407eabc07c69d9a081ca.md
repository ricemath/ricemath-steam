Review the existing XLL documentation change and the reported 489-line budget failure.
Reduce the change to the 400-line budget while preserving the documented functions and harness checks.
Run the focused document harness and project gate; leave the result on disk for the launcher.
Found copied replay code in harness.c; restored the existing replay.c include and reused invoke for document examples to remove duplication.
Gate exposed the fixed one-exception lint baseline: two C includes would require a forbidden baseline edit. Retained the established single include and shortened prose paragraphs plus reused invoke instead.
Kept the required single include exception, reused invoke, and removed redundant build prose; checking total diff size and rerunning compiler/lints and gate.
