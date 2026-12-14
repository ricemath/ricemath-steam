package steam

import (
	"fmt"
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func docFile(t *testing.T, path string) string {
	t.Helper()
	return string(repoFile(t, path))
}

func checkDocExamples(document, source string) error {
	file, err := parser.ParseFile(token.NewFileSet(), "example_test.go", source, parser.ParseComments)
	if err != nil {
		return err
	}
	parts := strings.Split(source, "// docs:start\n")
	if len(parts) != 3 {
		return fmt.Errorf("want two marked examples, got %d", len(parts)-1)
	}
	for _, part := range parts[1:] {
		code, _, ok := strings.Cut(part, "// docs:end")
		if !ok {
			return fmt.Errorf("missing docs:end")
		}
		lines := strings.Split(strings.TrimSuffix(code, "\t"), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		block := "```go\n" + strings.Join(lines, "\n") + "```"
		if !strings.Contains(document, block) {
			return fmt.Errorf("missing Go block beginning %q", lines[0])
		}
	}
	var output strings.Builder
	for _, example := range doc.Examples(file) {
		if example.Name == "B23Pressure" || example.Name == "_errors" {
			if example.Output == "" {
				return fmt.Errorf("marked example %s has no checked output", example.Name)
			}
			output.WriteString(example.Output)
		}
	}
	_, tail, ok := strings.Cut(document, "<!-- expected output of go/example_test.go -->\n```text\n")
	if !ok {
		return fmt.Errorf("missing example output block")
	}
	got, _, ok := strings.Cut(tail, "```")
	if !ok {
		return fmt.Errorf("unterminated example output block")
	}
	wantLines, gotLines := strings.Split(output.String(), "\n"), strings.Split(got, "\n")
	for i, want := range wantLines {
		if i >= len(gotLines) || gotLines[i] != want {
			return fmt.Errorf("example output line %d: want %q", i+1, want)
		}
	}
	if len(gotLines) != len(wantLines) {
		return fmt.Errorf("example output line %d: unexpected extra line", len(wantLines))
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	document := docFile(t, "docs/go.md")
	source := docFile(t, "go/example_test.go")
	if err := checkDocExamples(document, source); err != nil {
		t.Fatal(err)
	}
	// Changing the displayed result must identify the affected output line.
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, _ := strings.Cut(document, marker)
	mutated := before + marker + "wrong result" + after[strings.IndexByte(after, '\n'):]
	if err := checkDocExamples(mutated, source); err == nil || !strings.Contains(err.Error(), "line 1") {
		t.Fatalf("changed output must fail at line 1, got %v", err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := docFile(t, "docs/go.md")
	file, err := parser.ParseFile(token.NewFileSet(), "viscosity_test.go", docFile(t, "go/viscosity_test.go"), 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			entry, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			indexed, ok := entry.Value.(*ast.IndexExpr)
			if !ok {
				return true
			}
			name, ok := indexed.X.(*ast.Ident)
			if ok {
				count++
				if !strings.Contains(document, "`"+name.Name+"`") {
					t.Errorf("document missing Go function %s", name.Name)
				}
			}
			return true
		})
	}
	if count != 30 {
		t.Fatalf("want 30 mapped Go functions, got %d", count)
	}
}

func readLocal(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func checkReadme(readme, source string) error {
	headings := []string{
		"# steam, for Go", "## Install", "## Quick start", "## Functions", "## Errors",
		"## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
	}
	pos := 0
	for _, heading := range headings {
		i := strings.Index(readme[pos:], heading+"\n")
		if i < 0 || (i > 0 && readme[pos+i-1] != '\n') {
			return fmt.Errorf("section %q missing or out of order", heading)
		}
		pos += i + len(heading)
	}
	_, part, ok := strings.Cut(source, "// docs:start\n")
	if !ok {
		return fmt.Errorf("no marked example")
	}
	code, _, _ := strings.Cut(part, "// docs:end")
	_, goTail, ok := strings.Cut(readme, "```go\n")
	if !ok {
		return fmt.Errorf("missing Go block")
	}
	goBlock, _, _ := strings.Cut(goTail, "```")
	for _, line := range strings.Split(code, "\n") {
		line = strings.TrimPrefix(line, "\t")
		if line != "" && !strings.Contains(goBlock, line+"\n") {
			return fmt.Errorf("example line %q missing", line)
		}
	}
	file, err := parser.ParseFile(token.NewFileSet(), "example_test.go", source, parser.ParseComments)
	if err != nil {
		return err
	}
	var output string
	for _, example := range doc.Examples(file) {
		if example.Name == "B23Pressure" {
			output = example.Output
		}
	}
	_, tail, ok := strings.Cut(readme, "```text\n")
	if !ok {
		return fmt.Errorf("missing output block")
	}
	got, _, _ := strings.Cut(tail, "```")
	gotLines := strings.Split(got, "\n")
	for i, line := range strings.Split(output, "\n") {
		if i >= len(gotLines) || gotLines[i] != line {
			return fmt.Errorf("output line %d: want %q", i+1, line)
		}
	}
	return nil
}

func TestReadmeSectionsAndExample(t *testing.T) {
	readme, source := readLocal(t, "README.md"), readLocal(t, "example_test.go")
	if err := checkReadme(readme, source); err != nil {
		t.Fatal(err)
	}
	bad := strings.Replace(readme, "```text\nB23 pressure", "```text\nwrong pressure", 1)
	if err := checkReadme(bad, source); err == nil || !strings.Contains(err.Error(), "line 1") {
		t.Fatalf("changed output must fail at line 1, got %v", err)
	}
}

func TestPackageDocLinks(t *testing.T) {
	re := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := readLocal(t, name)
		for _, m := range re.FindAllStringSubmatch(text, -1) {
			link := m[1]
			if strings.HasPrefix(link, "https://") {
				continue
			}
			if anchor, ok := strings.CutPrefix(link, "#"); ok {
				// A # link must name a heading of the same page (GitHub rules: lower case, no backticks).
				found := false
				for _, line := range strings.Split(text, "\n") {
					if heading := strings.TrimLeft(line, "#"); heading != line && strings.HasPrefix(heading, " ") {
						slug := strings.ReplaceAll(strings.ToLower(strings.TrimSpace(heading)), "`", "")
						found = found || strings.ReplaceAll(slug, " ", "-") == anchor
					}
				}
				if !found {
					t.Errorf("%s: link %q has no heading", name, link)
				}
				continue
			}
			if _, err := os.Stat(link); err != nil {
				t.Errorf("%s: link %q: %v", name, link, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	text := readLocal(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("top version %v, want %s", m, Version)
	}
	if !strings.Contains(text, "go/v"+Version) {
		t.Fatal("tag form missing")
	}
}

func TestNoReplaceLines(t *testing.T) {
	bad := []string{"github.com/ricemath/ricemath-steam-rust/go", "replace ricemath.com/steam"}
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range entries {
		if e.IsDir() || e.Name() == "docs_test.go" {
			continue
		}
		text := readLocal(t, e.Name())
		for _, b := range bad {
			if strings.Contains(text, b) {
				t.Errorf("%s names %q", e.Name(), b)
			}
		}
	}
}
