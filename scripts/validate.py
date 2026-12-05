"""Independent schema and serialized-output checks (Python 3.11+)."""
import json
import pathlib
import subprocess
import tomllib
import tempfile
import jsonschema
import yaml

ROOT = pathlib.Path(__file__).resolve().parent.parent
schema_path = ROOT / "schemas/humanifest.schema.json"
assert schema_path.read_bytes() == (ROOT / "cli/schema/humanifest.schema.json").read_bytes()
schema = json.loads(schema_path.read_text())
jsonschema.Draft202012Validator.check_schema(schema)
validator = jsonschema.Draft202012Validator(schema)
subprocess.run(["cargo", "build", "--manifest-path", str(ROOT / "cli/Cargo.toml"), "--locked", "--bin", "humanifest"], check=True)
metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--no-deps", "--format-version", "1", "--manifest-path", str(ROOT / "cli/Cargo.toml")]))
bin_path = pathlib.Path(metadata["target_directory"]) / "debug/humanifest"
for path in sorted((ROOT / "examples").glob("*.toml")):
    data = tomllib.loads(path.read_text())
    validator.validate(data)
    subprocess.run([str(bin_path), str(path)], check=True, capture_output=True)
    for fmt, parser in [("json", json.loads), ("yaml", yaml.safe_load), ("schema-org", json.loads)]:
        result = subprocess.run([str(bin_path), "convert", fmt, "--input", str(path)], check=True, capture_output=True, text=True)
        output = parser(result.stdout)
        assert isinstance(output, dict)
        assert "api_keys" not in output
print("Schema, examples and JSON/YAML/Schema.org outputs validated independently")

# Negative and extension fixtures must produce the same verdict in both validators.
cases = [
    ("version='20260723'", True),
    ("version='20260723'\n[future]\ncustom={nested=[1,2]}", True),
    ("version='bad'", False),
    ("[person]\nname='Alex'", False),
    ("version=20260723", False),
    ("version='20260723'\n[person]\nroles='writer'", False),
    ("version='20260723'\n[communication]\nemoji_in_code='no'", False),
    ("version='20260723'\n[technical.languages]\nprimary=[1]", False),
    ("version='20260723'\n[technical.frameworks]\ncustom='wrong'", False),
    ("version='20260723'\n[technical.tools]\npackage_managers=42", False),
    ("version='20260723'\n[preferences.code]\nline_length='wide'", False),
    ("version='20260723'\n[domains.learning]\ncurrent=[false]", False),
    ("version='20260723'\n[[projects.active]]\nname=''", False),
    ("version='20260723'\n[[projects.active]]\npath='.'", False),
    ("version='20260723'\n[context]\ncustom=42", False),
    ("version='20260723'\n[boundaries]\nno='wrong'", False),
    ("version='20260723'\n[links]\ncustom=[]", False),
    ("version='20260723'\n[api_keys]\ncustom=42", False),
]
with tempfile.TemporaryDirectory() as temporary:
    fixture = pathlib.Path(temporary) / "fixture.toml"
    for text, expected in cases:
        assert validator.is_valid(tomllib.loads(text)) == expected, text
        fixture.write_text(text)
        result = subprocess.run([str(bin_path), str(fixture)], capture_output=True)
        assert (result.returncode == 0) == expected, text
    # Independent parsers check escaped names, multiline values, empty person.
    for text in ["version='20260723'\n[person]", 'version="20260723"\n[person]\nname="A \\"quote\\" and \\n newline"']:
        fixture.write_text(text)
        for fmt, parser in [("json", json.loads), ("yaml", yaml.safe_load), ("schema-org", json.loads)]:
            result = subprocess.run([str(bin_path), "convert", fmt, "--input", str(fixture)], capture_output=True, text=True, check=True)
            parsed = parser(result.stdout)
            if "name" in tomllib.loads(text).get("person", {}):
                name = parsed["name"] if fmt == "schema-org" else parsed["person"]["name"]
                assert name == tomllib.loads(text)["person"]["name"]
print(f"{len(cases)} schema/CLI conformance cases and escaped exports passed")
