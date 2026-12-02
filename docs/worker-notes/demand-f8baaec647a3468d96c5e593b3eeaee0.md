I will add the standard-library Go foundation and tests before implementing its API.
I will preserve existing gate steps and append the five requested Go checks.
I will validate with focused Go tests and the complete project gate, and measure Go check time.
The launcher owns commits; I will leave the requested timing here for its commit message.

Read project rules; CodeGraph index is empty, so inspected requested source directly. Next: write failing Go tests.
Failing test confirmed: fixture package missing. Added Go API and reader; next run formatting, race tests, and strict lint.
