# Cornell box path tracer: prompt comparison (run 1, 2026-12-05)

Same harness contract for all variants (dir, CLI flags, PNG output, no subagents). Model: Claude Opus 5.5 for every agent.

| Variant | Prompt | Agents | Tokens | Agent wall time | Render 512², 1024 spp | Noise RMSE @64 spp | Dev. from B/C/D median | Spec-correct |
|---|---|---|---|---|---|---|---|---|
| A | one line, terse | 1 | 55.8k | 92 s | 106 s | 0.0158 | 0.099 | n/a (no spec; chose measured Cornell data, warm light) |
| B | detailed spec | 1 | 52.6k | 67 s | 63 s | 0.0173 | 0.004 | yes |
| C | spec + plan, tests first, verify loop | 1 | 76.2k | 233 s | 32 s | 0.0146 | 0.003 | yes, 5 test groups |
| D | spec + roles, spawn/join (architect → 3 parallel → tester) | 5 | 304.7k | 240 s critical path (377 s summed) | 49 s | 0.0184 | 0.004 | yes, 11 tests |

Notes
- A, B, C and D's architect ran at the same time on a 4-core machine, so wall times include contention.
- Each agent's tokens include its fixed startup context (guess: most of the ~50k floor), which penalises multi-agent D.
- Renders were timed one at a time afterwards. Noise = RMSE of the 64 spp image against the same variant's 1024 spp image.
- D's tester found no integration bugs: the INTERFACES.md contract held across the parallel roles.
