use crate::ipr::types::{PhonemeGraph, PhonemeNode};

#[inline]
fn phoneme_cost(a: &PhonemeNode, b: &PhonemeNode) -> u32 {
    if a.code == b.code {
        0
    } else if a.class == b.class {
        1 + u32::from(a.weight.abs_diff(b.weight))
    } else {
        2 + u32::from(a.weight.abs_diff(b.weight))
    }
}

/// Computes a simple phonetic distance between two phoneme graphs using dynamic programming.
/// Lower scores mean closer phonetic similarity.
pub fn phonetic_distance(a: &PhonemeGraph, b: &PhonemeGraph) -> u32 {
    let la = a.len;
    let lb = b.len;
    let mut dp = vec![vec![0u32; lb + 1]; la + 1];

    for i in 1..=la {
        dp[i][0] = dp[i - 1][0] + 2;
    }
    for j in 1..=lb {
        dp[0][j] = dp[0][j - 1] + 2;
    }

    for i in 1..=la {
        for j in 1..=lb {
            let subst = dp[i - 1][j - 1] + phoneme_cost(&a.nodes[i - 1], &b.nodes[j - 1]);
            let delete = dp[i - 1][j] + 2;
            let insert = dp[i][j - 1] + 2;
            dp[i][j] = subst.min(delete).min(insert);
        }
    }

    dp[la][lb]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipr::types::{PhonemeGraph, PhonemeNode, PhonemeClass};

    fn build_graph<'a>(codes: &'a [&'a str]) -> PhonemeGraph<'a> {
        let mut graph = PhonemeGraph::new("test");
        for code in codes {
            graph.push_node(PhonemeNode::new(code, PhonemeClass::Consonant, 1)).unwrap();
        }
        graph
    }

    #[test]
    fn test_phonetic_distance_same() {
        let a = build_graph(&["k", "sh"]);
        let b = build_graph(&["k", "sh"]);
        assert_eq!(phonetic_distance(&a, &b), 0);
    }

    #[test]
    fn test_phonetic_distance_similar() {
        let a = build_graph(&["l", "k", "s", "h"]);
        let b = build_graph(&["l", "a", "k", "s", "h"]);
        assert!(phonetic_distance(&a, &b) > 0);
    }
}
