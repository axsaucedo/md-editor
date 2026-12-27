# How a change gets in

A diagram stands between the words, as wide as it needs to be.

```mermaid
flowchart TD
    idea([An idea]) --> plan["Write the plan<br/><i>one page</i>"]
    plan --> ok{Is it clear?}
    ok -- no --> plan
    ok -->|yes| build
    subgraph work["The work"]
        build[Build it] ==> check[Check it]
        check -.-> store[(What we learned)]
    end
    check --> done(Merged):::good
    classDef good fill:#d4edda,stroke:#28a745,color:#155724,rx:8
    click plan "https://example.com"
```

And the text goes on under it.

# Wider than the page

```mermaid
flowchart LR
    a[Read the brief] --> b[Look at the code] --> c[Write a test] --> d[See it fail] --> e[Write the code] --> f[See it pass] --> g[Read it again] --> h[Commit] --> i[Say what was run]
```

It runs off the right edge, and what is under it does not.

# What is not drawn

```mermaid
gantt
    title A plan
    section One
    Build :a1, 2026-12-01, 3d
```

An arrow that is not read, so that nothing is missing without a word:

```mermaid
flowchart LR
    a --> b
    b --x c
```