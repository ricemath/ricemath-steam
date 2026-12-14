package steam

import (
	"flag"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// docExample is one Go code block of a page and the text block after it.
type docExample struct {
	code     string
	output   string
	name     string // the function section that holds the block, or "" for quick start
	outStart int    // index of the first output line in the page lines
	outEnd   int    // index of the closing fence of the output block
	indent   string
}

// docsRegen rewrites the printed text of the pages from the real run. Use: go test -run Readme . -args -docs-regen
var docsRegen = flag.Bool("docs-regen", false, "write the real printed text into README.md and docs/perl.md")

var sectionName = regexp.MustCompile("^### `([^`]+)`")

func normName(s string) string {
	return strings.ToLower(strings.NewReplacer("_", "", "`", "", "()", "").Replace(s))
}

// pageExamples lists each fenced block of the language that is followed by a text block.
func pageExamples(lines []string, language string) []docExample {
	var found []docExample
	section := ""
	for i := 0; i < len(lines); i++ {
		if m := sectionName.FindStringSubmatch(lines[i]); m != nil {
			section = normName(m[1])
		} else if strings.HasPrefix(lines[i], "## ") {
			section = ""
		}
		trimmed := strings.TrimLeft(lines[i], " ")
		if trimmed != "```"+language {
			continue
		}
		indent := lines[i][:len(lines[i])-len(trimmed)]
		end := i + 1
		for end < len(lines) && strings.TrimLeft(lines[end], " ") != "```" {
			end++
		}
		code := stripIndent(lines[i+1:end], indent)
		next := end + 1
		for next < len(lines) && strings.TrimSpace(lines[next]) == "" {
			next++
		}
		if next >= len(lines) || strings.TrimLeft(lines[next], " ") != "```text" {
			i = end
			continue
		}
		close := next + 1
		for close < len(lines) && strings.TrimLeft(lines[close], " ") != "```" {
			close++
		}
		found = append(found, docExample{
			code:     strings.Join(code, "\n") + "\n",
			output:   strings.Join(stripIndent(lines[next+1:close], indent), "\n"),
			name:     section,
			outStart: next + 1,
			outEnd:   close,
			indent:   indent,
		})
		i = close
	}
	return found
}

func stripIndent(lines []string, indent string) []string {
	out := make([]string, len(lines))
	for i, line := range lines {
		out[i] = strings.TrimPrefix(line, indent)
	}
	return out
}

// runExamples runs every block and returns the printed text of each one.
func runExamples(t *testing.T, examples []docExample) []string {
	t.Helper()
	root, err := os.MkdirTemp(".", "_docs_run_")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(root) })
	results := make([]string, len(examples))
	var snippets strings.Builder
	var calls strings.Builder
	snippets.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math\"\n\n\tsteam \"ricemath.com/steam\"\n)\n\nvar (\n\t_ = errors.Is\n\t_ = math.Pi\n)\n\n")
	for i, e := range examples {
		if strings.HasPrefix(e.code, "package main") {
			dir := filepath.Join(root, fmt.Sprintf("prog%d", i))
			if err := os.Mkdir(dir, 0o755); err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(e.code), 0o644); err != nil {
				t.Fatal(err)
			}
			results[i] = goRun(t, "./"+filepath.ToSlash(dir))
			continue
		}
		fmt.Fprintf(&snippets, "func example%d() {\n%s}\n\n", i, e.code)
		fmt.Fprintf(&calls, "\tfmt.Println(\"=== %d\")\n\texample%d()\n", i, i)
	}
	snippets.WriteString("func main() {\n" + calls.String() + "}\n")
	dir := filepath.Join(root, "snippets")
	if err := os.Mkdir(dir, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(snippets.String()), 0o644); err != nil {
		t.Fatal(err)
	}
	printed := goRun(t, "./"+filepath.ToSlash(dir))
	for _, part := range strings.Split(printed, "=== ")[1:] {
		var index int
		head, body, _ := strings.Cut(part, "\n")
		if _, err := fmt.Sscan(head, &index); err != nil {
			t.Fatalf("bad marker %q", head)
		}
		results[index] = strings.TrimSuffix(body, "\n")
	}
	return results
}

func goRun(t *testing.T, target string) string {
	t.Helper()
	out, err := exec.Command("go", "run", target).CombinedOutput()
	if err != nil {
		t.Fatalf("go run %s: %v\n%s", target, err, out)
	}
	return strings.TrimSuffix(string(out), "\n")
}

func TestReadmeExamplesRunAndMatch(t *testing.T) {
	lines := strings.Split(readLocal(t, "README.md"), "\n")
	examples := pageExamples(lines, "go")
	if len(examples) < 32 {
		t.Fatalf("want an example for each function and two programs, got %d", len(examples))
	}
	results := runExamples(t, examples)
	if *docsRegen {
		regenerate(t, lines, examples, results)
		return
	}
	for i, e := range examples {
		if results[i] != e.output {
			t.Errorf("README example %d (%s): printed %q, page shows %q", i, e.name, results[i], e.output)
		}
	}
}

func TestReadmeHasASectionForEveryFunction(t *testing.T) {
	text := readLocal(t, "README.md")
	names := regexp.MustCompile(`(?m)^func ([A-Z]\w*)\[T Float\]`)
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		for _, m := range names.FindAllStringSubmatch(readLocal(t, f), -1) {
			count++
			if !strings.Contains(text, "\n### `"+m[1]+"`\n") {
				t.Errorf("README has no section for %s", m[1])
			}
		}
	}
	if count != 30 {
		t.Fatalf("want 30 public functions, got %d", count)
	}
	for _, label := range []string{"- **In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**", "- **Errors:**", "- **Example:**", "- **Method:**"} {
		if strings.Count(text, label) != 30 {
			t.Errorf("want 30 uses of %s, got %d", label, strings.Count(text, label))
		}
	}
}

// regenerate writes the real printed text into the page. It runs only with the flag -docs-regen.
// It also fills the Perl page from the Go result of the same call (same print format).
func regenerate(t *testing.T, lines []string, examples []docExample, results []string) {
	t.Helper()
	fill := func(path string, source []string, blocks []docExample, pick func(docExample) (string, bool)) {
		for i := len(blocks) - 1; i >= 0; i-- {
			text, ok := pick(blocks[i])
			if !ok {
				continue
			}
			var body []string
			for _, line := range strings.Split(text, "\n") {
				body = append(body, blocks[i].indent+line)
			}
			source = append(source[:blocks[i].outStart], append(body, source[blocks[i].outEnd:]...)...)
		}
		if err := os.WriteFile(path, []byte(strings.Join(source, "\n")), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	byName := map[string]string{}
	for i, e := range examples {
		if e.name != "" {
			byName[e.name] = results[i]
		}
	}
	fill("README.md", lines, examples, func(e docExample) (string, bool) {
		for i := range examples {
			if examples[i].outStart == e.outStart {
				return results[i], true
			}
		}
		return "", false
	})
	perlText, err := os.ReadFile("../docs/perl.md")
	if err != nil {
		t.Fatal(err)
	}
	perl := strings.Split(string(perlText), "\n")
	blocks := pageExamples(perl, "perl")
	fill("../docs/perl.md", perl, blocks, func(e docExample) (string, bool) {
		text, ok := byName[e.name]
		return text, ok && e.name != ""
	})
}
