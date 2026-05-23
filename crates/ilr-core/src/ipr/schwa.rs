use crate::ipr::types::{PhonemeGraph, PhonemeNode, PhonemeClass};

/// checks if a node is a schwa vowel (i.e. 'a')
#[inline]
pub fn is_schwa(node: &PhonemeNode) -> bool {
    node.class == PhonemeClass::Vowel && node.code == [b'a', 0, 0, 0]
}

/// checks if a node is a consonant (regular consonant, fricative, or nasal)
#[inline]
pub fn is_consonant(node: &PhonemeNode) -> bool {
    matches!(
        node.class,
        PhonemeClass::Consonant | PhonemeClass::Fricative | PhonemeClass::Nasal
    )
}

/// Deletes a node at the specified index from the PhonemeGraph in-place (0-Allocation)
pub fn delete_node(graph: &mut PhonemeGraph, idx: usize) {
    if idx >= graph.len {
        return;
    }
    
    // Shift nodes to the left
    for i in idx..(graph.len - 1) {
        graph.nodes[i] = graph.nodes[i + 1];
    }
    
    // Reset the last node
    graph.nodes[graph.len - 1] = PhonemeNode {
        code: [0; 4],
        class: PhonemeClass::Consonant,
        weight: 0,
    };
    
    // Shift edges and decrement references
    for i in idx..(graph.len - 1) {
        let next_edge = graph.edges[i + 1];
        if next_edge > idx as u8 {
            graph.edges[i] = next_edge - 1;
        } else {
            graph.edges[i] = next_edge;
        }
    }
    graph.edges[graph.len - 1] = 0;
    
    // Update preceding edges that point to or past the deleted node
    for i in 0..idx {
        let edge = graph.edges[i];
        if edge > idx as u8 {
            graph.edges[i] = edge - 1;
        } else if edge == idx as u8 {
            // Point to next node (which is now at idx)
            graph.edges[i] = idx as u8;
        }
    }
    
    graph.len -= 1;
}

/// Applies Terminal Schwa Deletion, Medial Schwa Deletion, and Conjunct Exceptions in-place.
pub fn apply_schwa_deletion(graph: &mut PhonemeGraph) {
    // 1. Terminal Rule (and Conjunct Exception)
    if graph.len >= 2 {
        let last_idx = graph.len - 1;
        if is_schwa(&graph.nodes[last_idx]) {
            let mut is_exception = false;
            if graph.len >= 3 {
                let prev1 = &graph.nodes[last_idx - 1];
                let prev2 = &graph.nodes[last_idx - 2];
                if is_consonant(prev1) && is_consonant(prev2) {
                    is_exception = true; // Conjunct exception
                }
            }
            if !is_exception {
                delete_node(graph, last_idx);
            }
        }
    }

    // 2. Medial Rule (VCV pattern: C1 + A + C2 + A + C3 + ...)
    let mut i = 0;
    while i + 4 < graph.len {
        let n0 = &graph.nodes[i];
        let n1 = &graph.nodes[i + 1];
        let n2 = &graph.nodes[i + 2];
        let n3 = &graph.nodes[i + 3];
        let n4 = &graph.nodes[i + 4];

        if is_consonant(n0)
            && is_schwa(n1)
            && is_consonant(n2)
            && is_schwa(n3)
            && is_consonant(n4)
        {
            // We have C1 - A - C2 - A - C3.
            // Check if there is some phoneme after C3.
            let has_following = i + 5 < graph.len;
            if has_following {
                delete_node(graph, i + 3);
            }
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipr::types::{PhonemeClass, PhonemeNode, PhonemeGraph};

    #[test]
    fn test_terminal_schwa_deletion() {
        // "कनक" -> K A N A K A -> K A N A K
        let mut graph = PhonemeGraph::new("कनक");
        graph.push_node(PhonemeNode::new("K", PhonemeClass::Consonant, 1)).unwrap();
        graph.push_node(PhonemeNode::new("a", PhonemeClass::Vowel, 1)).unwrap();
        graph.push_node(PhonemeNode::new("N", PhonemeClass::Consonant, 1)).unwrap();
        graph.push_node(PhonemeNode::new("a", PhonemeClass::Vowel, 1)).unwrap();
        graph.push_node(PhonemeNode::new("K", PhonemeClass::Consonant, 1)).unwrap();
        graph.push_node(PhonemeNode::new("a", PhonemeClass::Vowel, 1)).unwrap(); // Terminal schwa

        assert_eq!(graph.len, 6);
        apply_schwa_deletion(&mut graph);
        
        // Final schwa 'a' should be deleted
        assert_eq!(graph.len, 5);
        assert_eq!(graph.nodes[4].code, [b'K', 0, 0, 0]);
    }

    #[test]
    fn test_conjunct_exception() {
        // "कष्ट" -> K A SH T A -> K A SH T A (no terminal deletion due to conjunct SH-T)
        let mut graph = PhonemeGraph::new("कष्ट");
        graph.push_node(PhonemeNode::new("K", PhonemeClass::Consonant, 1)).unwrap();
        graph.push_node(PhonemeNode::new("a", PhonemeClass::Vowel, 1)).unwrap();
        graph.push_node(PhonemeNode::new("SH", PhonemeClass::Fricative, 1)).unwrap();
        graph.push_node(PhonemeNode::new("T", PhonemeClass::Consonant, 1)).unwrap();
        graph.push_node(PhonemeNode::new("a", PhonemeClass::Vowel, 1)).unwrap(); // Terminal schwa

        assert_eq!(graph.len, 5);
        apply_schwa_deletion(&mut graph);
        
        // Final schwa should NOT be deleted
        assert_eq!(graph.len, 5);
        assert_eq!(graph.nodes[4].code, [b'a', 0, 0, 0]);
    }

    #[test]
    fn test_medial_schwa_deletion() {
        // "करवट" -> K A R A V A T A -> (terminal deletion) K A R A V A T -> (medial deletion) K A R V A T
        let mut graph = PhonemeGraph::new("करवट");
        graph.push_node(PhonemeNode::new("K", PhonemeClass::Consonant, 1)).unwrap();
        graph.push_node(PhonemeNode::new("a", PhonemeClass::Vowel, 1)).unwrap();
        graph.push_node(PhonemeNode::new("R", PhonemeClass::Consonant, 1)).unwrap();
        graph.push_node(PhonemeNode::new("a", PhonemeClass::Vowel, 1)).unwrap(); // Medial schwa
        graph.push_node(PhonemeNode::new("V", PhonemeClass::Consonant, 1)).unwrap();
        graph.push_node(PhonemeNode::new("a", PhonemeClass::Vowel, 1)).unwrap();
        graph.push_node(PhonemeNode::new("T", PhonemeClass::Consonant, 1)).unwrap();
        graph.push_node(PhonemeNode::new("a", PhonemeClass::Vowel, 1)).unwrap(); // Terminal schwa

        assert_eq!(graph.len, 8);
        apply_schwa_deletion(&mut graph);

        // Terminal schwa deleted -> 7 nodes.
        // Medial schwa deleted -> 6 nodes.
        // Final nodes: K, a, R, V, a, T
        assert_eq!(graph.len, 6);
        assert_eq!(graph.nodes[0].code, [b'K', 0, 0, 0]);
        assert_eq!(graph.nodes[1].code, [b'a', 0, 0, 0]);
        assert_eq!(graph.nodes[2].code, [b'R', 0, 0, 0]);
        assert_eq!(graph.nodes[3].code, [b'V', 0, 0, 0]);
        assert_eq!(graph.nodes[4].code, [b'a', 0, 0, 0]);
        assert_eq!(graph.nodes[5].code, [b'T', 0, 0, 0]);
    }
}
