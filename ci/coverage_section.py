# SPDX-License-Identifier: Apache-2.0
"""Render the measured-coverage section of COVERAGE.md from a snapshot and report."""
import re

from coverage_metrics import proof_depth

START = '<!-- measured coverage: begin -->'
END = '<!-- measured coverage: end -->'
FENCE = re.compile(r' {0,3}(`{3,}|~{3,})')


def unfenced_lines(text):
    """(line number, offset, line without its ending) for each line outside fenced code blocks."""
    fence = None
    offset = 0
    for number, raw in enumerate(text.splitlines(keepends=True), 1):
        line, start = raw.rstrip('\r\n'), offset
        offset += len(raw)
        match = FENCE.match(line)
        if fence:
            if match and match.group(1).startswith(fence) and not line[match.end():].strip():
                fence = None
        elif match:
            fence = match.group(1)
        else:
            yield number, start, line


def marker_offset(text, marker):
    """Offset of the one line that starts with marker; prose and code blocks never match."""
    found = [(number, start) for number, start, line in unfenced_lines(text) if line.startswith(marker)]
    if not found:
        raise ValueError(f'no line starts with {marker}')
    if len(found) > 1:
        raise ValueError(f'{marker} starts more than one line ({", ".join(str(n) for n, _ in found)})')
    return found[0][1]


def measured_span(text):
    """Offsets of the begin marker and of the end marker around the measured section."""
    start, end = marker_offset(text, START), marker_offset(text, END)
    if end < start:
        raise ValueError(f'{END} comes before {START}')
    return start, end


def measured_section(b, r):
    rows = []
    for key in ['proven', 'tested', 'unverified']:
        rows.append(f"| {key} | {b[key]} | {100*b[key]/b['total']:.2f}% |")
    ratio = 'n/a' if b['proof_ratio'] is None else f"{b['proof_ratio']:.2f}"
    section = START + '\n\n| Security runtime | Lines | Share |\n| --- | ---: | ---: |\n' + '\n'.join(rows)
    section += f"\n\nTotal: **{b['total']}** first-party security runtime SLoC. Proven includes explicitly labelled\n`proven-extracted` hax credit ({b['statuses'].get('proven-extracted',0)} lines); Verus proven: {b['statuses'].get('proven',0)} lines.\n"
    proof = r['proof_ratio']
    proven_runtime = proof['proven_runtime_sloc'] + proof['proven_extracted_runtime_sloc']
    section += f"\nProof-to-code ratio: **{ratio}** ({b['proof_sloc']} proof SLoC / {proven_runtime} proven + proven-extracted runtime SLoC); informational, never blocking.\n"
    section += (f"\nProof components: {proof['fstar_annotation_sloc']} hax annotation SLoC, "
                f"{proof['fstar_cfg_hax_sloc']} standalone `cfg(hax)` proof-code SLoC, "
                f"and {proof['fstar_cfg_hax_inline_sloc']} inline `cfg(hax)` SLoC "
                "(overlaps count once). "
                f"F* models: {proof['fstar_model_sloc']} SLoC of trusted assumptions, excluded from the ratio.\n")
    if proof['modules']:
        section += '\n| Module | Proven runtime | Proof SLoC | Proof / proven runtime |\n| --- | ---: | ---: | ---: |\n'
    for mod in proof['modules']:
        proven = mod['proven_runtime_sloc'] + mod['proven_extracted_runtime_sloc']
        val = 'n/a' if mod['ratio'] is None else f"{mod['ratio']:.2f}"
        if proven or mod['proof_sloc']:
            section += f"| {mod['crate_name']}::{mod['module']} | {proven} | {mod['proof_sloc']} | {val} |\n"
    section += depth_table(proof_depth(r))
    section += '\n' + END
    return section


def depth_table(depth):
    if depth is None:
        return ''
    proven = sum(depth.values())
    rows = [('safety-only', 'safety_only'),
            ('functional, checked only against own code', 'functional_own_code_only'),
            ('functional', 'functional')]
    share = lambda n: 0.0 if proven == 0 else 100 * n / proven
    table = '\n### Proof depth\n\n| Contract depth | Lines | Share of proven lines |\n| --- | ---: | ---: |\n'
    table += ''.join(f"| {label} | {depth[key]} | {share(depth[key]):.2f}% |\n" for label, key in rows)
    return table + ('\nSafety-only means proven free of panics, overflows and out-of-bounds access, including '
                    'length and range facts; it says nothing about what the code computes.\n')
