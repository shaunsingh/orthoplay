use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchRule {
    ExactOnce,
    ExactCount(usize),
    /// Replace one block up to (but not including) the following marker.
    Until(&'static str),
}

#[derive(Debug, Clone, Copy)]
pub struct Patch {
    pub id: &'static str,
    pub rationale: &'static str,
    pub rule: MatchRule,
    pub target: &'static str,
    pub replacement: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSpan {
    pub patch_id: &'static str,
    pub start: usize,
    pub end: usize,
    pub replacement: &'static str,
}

#[derive(Debug, Clone)]
pub struct PatchResult {
    pub output: String,
    pub spans: Vec<ResolvedSpan>,
    pub delta_bytes: isize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchError {
    EmptyTarget {
        id: &'static str,
    },
    MissingEnd {
        id: &'static str,
        marker: &'static str,
    },
    MatchCountMismatch {
        id: &'static str,
        expected: usize,
        actual: usize,
    },
    OverlappingSpans {
        first_id: &'static str,
        first_end: usize,
        second_id: &'static str,
        second_start: usize,
    },
}

impl fmt::Display for PatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTarget { id } => write!(f, "patch '{id}' has empty target"),
            Self::MissingEnd { id, marker } => {
                write!(f, "patch '{id}' missing end marker {marker:?}")
            }
            Self::MatchCountMismatch {
                id,
                expected,
                actual,
            } => write!(
                f,
                "patch '{id}' expected {expected} match(es), found {actual}"
            ),
            Self::OverlappingSpans {
                first_id,
                first_end,
                second_id,
                second_start,
            } => write!(
                f,
                "overlapping spans: '{first_id}' ends at {first_end} > '{second_id}' starts at {second_start}"
            ),
        }
    }
}

impl std::error::Error for PatchError {}

// single-pass splice requires sorted disjoint spans so patch order never affects output
pub fn apply_all(input: &str, patches: &[Patch]) -> Result<PatchResult, PatchError> {
    let mut spans = resolve_spans(input, patches)?;
    spans.sort_by_key(|s| (s.start, s.end));

    for pair in spans.windows(2) {
        if pair[0].end > pair[1].start {
            return Err(PatchError::OverlappingSpans {
                first_id: pair[0].patch_id,
                first_end: pair[0].end,
                second_id: pair[1].patch_id,
                second_start: pair[1].start,
            });
        }
    }

    let delta: isize = spans
        .iter()
        .map(|s| s.replacement.len().cast_signed() - (s.end - s.start).cast_signed())
        .sum();
    let out_len = (input.len().cast_signed() + delta).cast_unsigned();
    let mut output = String::with_capacity(out_len);

    let mut cursor = 0usize;
    for s in &spans {
        output.push_str(&input[cursor..s.start]);
        output.push_str(s.replacement);
        cursor = s.end;
    }
    output.push_str(&input[cursor..]);

    Ok(PatchResult {
        output,
        spans,
        delta_bytes: delta,
    })
}

fn resolve_spans(input: &str, patches: &[Patch]) -> Result<Vec<ResolvedSpan>, PatchError> {
    let mut spans = Vec::with_capacity(patches.len());

    for p in patches {
        if p.target.is_empty() {
            return Err(PatchError::EmptyTarget { id: p.id });
        }
        let expected = match p.rule {
            MatchRule::ExactOnce | MatchRule::Until(_) => 1,
            MatchRule::ExactCount(n) => n,
        };
        let before = spans.len();
        for (start, matched) in input.match_indices(p.target) {
            let mut end = start + matched.len();
            if let MatchRule::Until(marker) = p.rule {
                end += input[end..]
                    .find(marker)
                    .ok_or(PatchError::MissingEnd { id: p.id, marker })?;
            }
            spans.push(ResolvedSpan {
                patch_id: p.id,
                start,
                end,
                replacement: p.replacement,
            });
        }
        let found = spans.len() - before;
        if found != expected {
            return Err(PatchError::MatchCountMismatch {
                id: p.id,
                expected,
                actual: found,
            });
        }
    }
    Ok(spans)
}
