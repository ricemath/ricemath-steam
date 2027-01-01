Implement the eleven assigned Ada language gaps using existing C bindings and replay data.
Read the repository and Ada rules, then add focused Ada tests before implementation.
Regenerate only the Ada gap list and run the relevant checks; the full gate is reserved for the factory.
Found existing native ionization names and tests; steam_state is a distinct whole-state C record, so it needs a binding.
Add an optional C ABI package for bulk/registry/whole-state calls, keeping native generic packages independent.
The new C API test failed as expected before its package existed. Added exact C record layouts and imports, with pointer lifetime and size contracts.
