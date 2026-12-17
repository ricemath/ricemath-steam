undef $/;
my $s = <STDIN>;
$s =~ s/(#\[test\]\nfn \w+\(\) \{\n)/$1    if !python_available() {\n        return;\n    }\n/g;
$s .= "\n/// Tells whether `python3` runs; the tests of the repository tools skip with a reason when it does not.\nfn python_available() -> bool {\n    let found = Command::new(\"python3\").arg(\"--version\").output().is_ok();\n    if !found {\n        eprintln!(\"skipped: python3 is not installed, and this test checks a repository tool\");\n    }\n    found\n}\n";
print $s;
