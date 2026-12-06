Start: investigate gate failure (harness.c includeNestedTooDeeply / xll_abi.h #error) from cppcheck; fix docs.c warnings only.
Reverted circular-include hack in docs.c/harness.c (cause of cppcheck failure); gate does not compile docs.c standalone.
