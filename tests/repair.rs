use capability_spec::graph::DependencyGraph;
use capability_spec::scoring::*;
use capability_spec::semver::SemVer;
use capability_spec::{Capability, CapabilitySchema};

fn schema(items: &[(&str, f64)]) -> CapabilitySchema {
    let mut s = CapabilitySchema::default();
    for &(name, confidence) in items {
        let cap = Capability {
            name: name.into(),
            confidence,
            ..Default::default()
        };
        s.capabilities.insert(name.into(), cap);
    }
    s
}

#[test]
fn multibyte_date_is_unknown_not_a_panic() {
    let mut cap = Capability::new("x", 1.0);
    cap.last_used = "2025-01-1é".into();
    assert_eq!(score_capability(&cap), 0.3);
}

#[test]
fn compatibility_respects_patch() {
    for a in 0..3u32 {
        for b in 0..3 {
            for c in 0..3 {
                for d in 0..3 {
                    let have = SemVer::new(1, a, b);
                    let need = SemVer::new(1, c, d);
                    assert_eq!(have.is_compatible(&need), (a, b) >= (c, d), "{have} {need}");
                }
            }
        }
    }
}

#[test]
fn invalid_confidence_is_not_a_score() {
    for bad in [f64::NAN, 5.0, -1.0] {
        let s = schema(&[("x", bad), ("good", 0.9)]);
        assert!(score_schema(&s).is_nan(), "{bad}");
        assert!(compatibility_score(&s, &schema(&[("x", 0.9)])).is_nan());
        assert_eq!(rank_capabilities(&s), ["good", "x"]);
    }
}

#[test]
fn ties_rank_by_name() {
    for _ in 0..50 {
        let s = schema(&[("b", 0.5), ("d", 0.5), ("a", 0.5), ("c", 0.5)]);
        assert_eq!(rank_capabilities(&s), ["a", "b", "c", "d"]);
    }
}

#[test]
fn common_dependency_choice_is_stable() {
    for _ in 0..50 {
        let mut g = DependencyGraph::new();
        for from in ["a", "b"] {
            for to in ["y", "x", "z", "w"] {
                g.add_edge(from, to);
            }
        }
        assert_eq!(g.lowest_common_ancestor("a", "b").as_deref(), Some("w"));
    }
}
