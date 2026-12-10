# xmip-core-report-cloud-act

CLOUD Act, as the Regulation Quest probes it (ADR-0072, amendment
2026-12-08). The Clarifying Lawful Overseas Use of Data Act, 18 U.S.C. §
2713, the United States' reach to what a provider holds wherever it is
stored: the installation's exposure, the four requirements of
`xmip-core-report-exposure`, each cited here. Moved here whole from
`xmip-core-report` on 2026-12-09, its tests with it.

| Item | What it is |
| --- | --- |
| `CloudAct` | The `report::Regulation`, offered on every surface as `CLOUD Act`, its requirements in order |
| `tests.rs` | Every state of every probe, and every word the regulation says held to ADR-0072 clause 8 (`report::fixture::held_to_its_words`) |

Each requirement, its citation and what its probe finds is tabled once, in
ADR-0072's amendment of 2026-12-08; the text read, and when, is in
`src/lib.rs`. A finding is evidence, a gap or not applicable, never a
verdict: whether an installation meets the regulation is its owner's legal
judgment.

`xmip-core-operate` composes it among the regulations every surface offers,
the Regulation Report's choices (`reports::regulations()`); nothing else
names it.

`architecture.toml` carries the maturity.

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
