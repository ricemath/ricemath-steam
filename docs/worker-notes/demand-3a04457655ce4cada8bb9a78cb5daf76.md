Review failures: README had the word "uncertain" before its "Numbers with an uncertainty" section (test uncertain_guide). The relative-link failure was already fixed (https link).
Fix: moved the uncertain_rest block into a new README section "More forms with a standard deviation" placed after that section.
Ran: readme_for_users, uncertain_guide (pass); doc_examples fails only because ignored CHANGELOG.md/PROVENANCE.md are not generated here (same on base).
