# 0001 · Start with a testing toolkit

Accepted for M0. [Audit](../../research/ecosystem-audit.md)

1. An independent framework duplicates bindings, packaging and UI work.
2. A thin layer over existing libraries is enough for this slice.
3. Contributing the example or richer viewport support upstream is credible. First identify a maintainer and a second use case.
4. Prioritize simulation and verification over widgets. The experiment links a host regression to the same pixels and events used by a device build.
5. Stop if another maintained project accepts the complete workflow or prospective users prefer firmware-native tools.

Choose 4 implemented via 2. Keep 3 open. Defer CLI design, public crates and compatibility guarantees. Reassess after one non-counter flow and actual device feedback.
