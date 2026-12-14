use orthoplay::fetch;
use orthoplay::manifest;
use orthoplay::patch::{self, MatchRule, Patch, PatchError};
use orthoplay::patches;
use orthoplay::verify;
use std::fs;
use std::path::Path;

struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = usize::try_from(self.next_u64() % (i as u64 + 1)).unwrap_or(0);
            slice.swap(i, j);
        }
    }
}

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
fn real_patches_commute_across_permutations() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let upstream = root.join("upstream");
    let js_path = upstream.join("assets").join(manifest::UPSTREAM_JS_NAME);
    let css_path = upstream.join("assets").join(manifest::UPSTREAM_CSS_NAME);
    if !js_path.is_file() || !css_path.is_file() {
        fetch::fetch_upstream(&upstream, false).expect("fetch upstream");
    }

    let raw_js = fs::read_to_string(&js_path).expect("read upstream js");
    let raw_css = fs::read_to_string(&css_path).expect("read upstream css");

    let base_js = fetch::sha256_hex(
        patch::apply_all(&raw_js, patches::JS_PATCHES)
            .unwrap()
            .output
            .as_bytes(),
    );
    let base_css = fetch::sha256_hex(
        patch::apply_all(&raw_css, patches::CSS_PATCHES)
            .unwrap()
            .output
            .as_bytes(),
    );

    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut js_perm = patches::JS_PATCHES.to_vec();
    let mut css_perm = patches::CSS_PATCHES.to_vec();

    for _ in 0..25 {
        rng.shuffle(&mut js_perm);
        rng.shuffle(&mut css_perm);
        let r_js = patch::apply_all(&raw_js, &js_perm).unwrap();
        let r_css = patch::apply_all(&raw_css, &css_perm).unwrap();
        assert_eq!(fetch::sha256_hex(r_js.output.as_bytes()), base_js);
        assert_eq!(fetch::sha256_hex(r_css.output.as_bytes()), base_css);
    }
}

#[test]
fn end_to_end_verify_and_js_runtime() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sum = verify::verify_site(
        &root.join("upstream"),
        &root.join("dist"),
        &root.join("tests/verify_patched_app.js"),
    )
    .expect("site verification failed");
    assert!(sum.asset_refs_checked >= 30);
    assert!(
        sum.runtime_lines
            .iter()
            .any(|l| l.contains("ALL PATCHED ORTHOPLAY VERIFICATION TESTS PASSED"))
    );
}
