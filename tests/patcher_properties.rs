use orthoplay::fetch;
use orthoplay::manifest;
use orthoplay::patch::{self, MatchRule, Patch, PatchError};
use orthoplay::patches;
use orthoplay::verify;
use std::fs;
use std::path::Path;

#[test]
fn patch_engine_rejects_overlaps_and_bad_cardinality() {
    let input = "alpha beta gamma beta";

    let overlapping = [
        Patch {
            id: "a",
            rationale: "",
            rule: MatchRule::ExactOnce,
            target: "alpha beta",
            replacement: "X",
        },
        Patch {
            id: "b",
            rationale: "",
            rule: MatchRule::ExactOnce,
            target: "beta gamma",
            replacement: "Y",
        },
    ];
    assert!(matches!(
        patch::apply_all(input, &overlapping),
        Err(PatchError::OverlappingSpans { .. })
    ));

    let bad_count = [Patch {
        id: "dup",
        rationale: "",
        rule: MatchRule::ExactOnce,
        target: "beta",
        replacement: "Z",
    }];
    assert_eq!(
        patch::apply_all(input, &bad_count).unwrap_err(),
        PatchError::MatchCountMismatch {
            id: "dup",
            expected: 1,
            actual: 2
        }
    );

    let exact_two = [Patch {
        id: "both",
        rationale: "",
        rule: MatchRule::ExactCount(2),
        target: "beta",
        replacement: "OMEGA",
    }];
    let res = patch::apply_all(input, &exact_two).unwrap();
    assert_eq!(res.output, "alpha OMEGA gamma OMEGA");
    assert_eq!(res.spans.len(), 2);
    assert_eq!(res.delta_bytes, 2);
}

#[test]
fn block_boundaries_are_exclusive_and_required() {
    let patch = Patch {
        id: "block",
        rationale: "",
        rule: MatchRule::Until(",next="),
        target: "first=",
        replacement: "first=42",
    };
    let result = patch::apply_all("first=é,next=0", &[patch]).unwrap();
    assert_eq!(result.output, "first=42,next=0");
    assert!(matches!(
        patch::apply_all("first=é", &[patch]),
        Err(PatchError::MissingEnd { .. })
    ));
}

#[test]
fn real_patches_are_order_independent() {
    let upstream = Path::new(env!("CARGO_MANIFEST_DIR")).join("upstream");
    let (js, css) = orthoplay::preview(&upstream).unwrap();
    for (name, rules, expected) in [
        (manifest::UPSTREAM_JS_NAME, patches::JS_PATCHES, js),
        (manifest::UPSTREAM_CSS_NAME, patches::CSS_PATCHES, css),
    ] {
        let input = fs::read_to_string(upstream.join("assets").join(name)).unwrap();
        let mut reversed = rules.to_vec();
        reversed.reverse();
        let actual = patch::apply_all(&input, &reversed).unwrap();
        assert_eq!(actual.spans, expected.spans);
        assert_eq!(
            fetch::sha256_hex(actual.output.as_bytes()),
            fetch::sha256_hex(expected.output.as_bytes())
        );
    }
}

#[test]
fn end_to_end_verify_and_js_runtime() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    verify::verify_site(
        &root.join("upstream"),
        &root.join("dist"),
        &root.join("tests/verify_patched_app.js"),
    )
    .expect("site verification failed");
}
