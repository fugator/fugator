"""Scratch: does a kernel of engine/gpu/ keep the order of its Float steps? Writes one variant into a checkout."""
import sys

root, variant = sys.argv[1], sys.argv[2]


def change(path, pairs):
    path = f"{root}/engine/gpu/{path}"
    text = open(path, encoding="utf-8").read()
    for old, new in pairs:
        assert text.count(old) == 1, (path, old, text.count(old))
        text = text.replace(old, new)
    open(path, "w", encoding="utf-8", newline="\n").write(text)


# Every computation shows its count, and more that a compiler could rearrange.
change("tests/operators.rs", [
    ("&& (exact || gpu.is_software())", "&& (exact || gpu.is_software())\n                && std::env::var(\"COUNT\").is_err()"),
    ("    if kind == Kind::Int {\n        all.push(Call(\"mod\"", """    let pair = |head, other| Call(head, vec![Call(other, vec![a(), b()]), b()]);
    all.push(pair("+", "-"));
    all.push(pair("-", "+"));
    all.push(pair("/", "*"));
    all.push(pair("<", "*"));
    all.push(pair("=", "/"));
    all.push(Call("-", vec![Call("+", vec![a(), b()]), a()]));
    all.push(Call("-", vec![Call("-", vec![a(), b()])]));
    all.push(Call("*", vec![a(), Call("/", vec![c(), b()])]));
    all.push(Call("+", vec![Call("*", vec![a(), b()]), Call("*", vec![a(), c()])]));
    all.push(Call("+", vec![Call("/", vec![a(), b()]), Call("/", vec![c(), b()])]));
    if kind == Kind::Int {
        all.push(Call("mod\""""),
])
kept = {
    "plain": None,
    "bits": "return bitcast<f32>(bitcast<u32>(x));",
    "zero": "return bitcast<f32>(bitcast<u32>(x) ^ nothing);",
}[variant]
if kept:
    change("src/wgsl.rs", [
        ('format!("({so_far} {sign} {next})")',
         'if kind == Kind::Float && !matches!(sign, "<" | "==") { format!("kept({so_far} {sign} {next})") } else { format!("({so_far} {sign} {next})") }'),
        ("fn quotient(a: i32", "var<private> nothing: u32;\nfn kept(x: f32) -> f32 {{ " + kept.replace("{", "{{") + " }}\nfn quotient(a: i32"),
        ("  let lane = place.x;\n", "  let lane = place.x;\n  nothing = place.y;\n"),
    ])
