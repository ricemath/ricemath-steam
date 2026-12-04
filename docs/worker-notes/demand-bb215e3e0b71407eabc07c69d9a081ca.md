Review the existing XLL documentation change and the reported 489-line budget failure.
Reduce the change to the 400-line budget while preserving the documented functions and harness checks.
Run the focused document harness and project gate; leave the result on disk for the launcher.
Found copied replay code in harness.c; restored the existing replay.c include and reused invoke for document examples to remove duplication.
