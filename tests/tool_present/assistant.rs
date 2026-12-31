//! Assistant catalogue checks without requiring a compiled C library.
use std::process::Command;

fn python(script: &str) {
    let output = Command::new("python3")
        .args(["-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs catalogue checks");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_function_and_false_example_are_reported() {
    python(
        r"
import runpy
m = runpy.run_path('tools/check_assistant.py')
def water(t: float) -> float:
    return t
entry = dict(function='water', summary='Water temperature', other_names=['heat', 'temperature'],
             group='state', whole_task=True, inputs=[dict(name='t', unit='K', meaning='temperature')],
             outputs=[dict(name='t', unit='K', meaning='temperature')], forms=[],
             example=dict(arguments=dict(t=300.0), result=300.0), source='definition')
data = dict(library='pyrmathsteam', groups=[dict(id='state', title='States')], functions=[entry])
assert m['self_test'](data, [['water temperature', 'water']] * 20, dict(water=water)) == []
assert 'water: no entry' in m['check'](dict(data, functions=[]), [], dict(water=water))
entry['example']['result'] = 301.0
assert any('water: the example' in e for e in m['check'](data, [], dict(water=water)))
",
    );
}

#[test]
fn every_question_finds_its_function() {
    python(
        r"
import json, pathlib, runpy
m = runpy.run_path('tools/check_assistant.py')
data = json.loads(pathlib.Path(m['DATA']).read_text())
questions = pathlib.Path(m['QUESTIONS']).read_text().splitlines()
assert 20 <= len(questions) <= 50
covered = set()
for line in questions:
    question, name = line.split('\t')
    assert name not in question
    assert name in m['search'](data['functions'], question)[:3], line
    covered.add(next(e['group'] for e in data['functions'] if e['function'] == name))
assert covered == {g['id'] for g in data['groups']}
",
    );
}

#[test]
fn dataclass_results_are_objects_and_copies_match() {
    python(
        r"
import dataclasses, pathlib, runpy
m = runpy.run_path('tools/check_assistant.py')
@dataclasses.dataclass
class Record:
    p: float
assert m['simple'](Record(3.0)) == {'p': 3.0}
assert pathlib.Path(m['DATA']).read_bytes() == pathlib.Path('python/pyrmathsteam/assistant.json').read_bytes()
",
    );
}

#[test]
fn compiled_functions_and_forms_are_discovered() {
    python(
        r"
import math, runpy, types
m = runpy.run_path('tools/check_assistant.py')
p = types.ModuleType('example')
p.water = math.sin
p.water_f32 = math.cos
p.Record = dict
assert set(m['public'](p)) == {'water'}
assert m['simple']([float('nan'), 1.0]) == [None, 1.0]
assert m['same']([1.0], [1.0 + 1e-14])
assert not m['same']([1.0], [2.0])
",
    );
}

#[test]
fn record_and_array_methods_and_keyword_options_are_supported() {
    python(
        r"
import array, collections, runpy
m = runpy.run_path('tools/check_assistant.py')
Record = collections.namedtuple('Record', ['values'])
assert m['simple'](Record(array.array('d', [1.0, 2.0]))) == {'values': [1.0, 2.0]}
class NoncallableMethods:
    _asdict = None
    tolist = None
    def __str__(self):
        return 'plain object'
assert m['simple'](NoncallableMethods()) == 'plain object'
def scale(value: float, **options: float) -> float:
    return value * options.get('factor', 1.0)
entry = {'example': {'arguments': {'value': 3.0, 'options': {'factor': 2.0}}}}
assert m['run'](scale, entry) == 6.0
entry['example']['arguments']['options'] = []
try:
    m['run'](scale, entry)
except TypeError as error:
    assert str(error) == 'example options must be a dictionary'
else:
    raise AssertionError('non-dictionary options accepted')
",
    );
}
