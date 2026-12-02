package steam

import (
	"fmt"
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"strings"
	"testing"
)

func docFile(t *testing.T, path string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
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
