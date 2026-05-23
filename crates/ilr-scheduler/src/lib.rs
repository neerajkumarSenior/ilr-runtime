use std::collections::{HashMap, VecDeque};
use sha2::{Sha256, Digest};
use thiserror::Error;
use parking_lot::Mutex;
use std::sync::Arc;

#[derive(Error, Debug)]
pub enum SchedulerError {
    #[error("Cyclic dependency detected")]
    CyclicDependency,
    #[error("Task {0} failed: {1}")]
    TaskExecutionFailed(usize, String),
    #[error("Task {0} not found")]
    TaskNotFound(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationType {
    Normalize,
    Tokenize,
    Transliterate,
    Custom(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Created,
    Waiting,
    Ready,
    Running,
    Completed,
    Failed,
    Cached,
}

#[derive(Debug, Clone)]
pub struct TaskNode {
    pub id: NodeId,
    pub operation: OperationType,
    pub dependencies: Vec<NodeId>,
    pub input_data: String,
    pub output_data: Option<String>,
    pub state: TaskState,
    pub state_hash: u64,
    pub priority: u8,
}

impl TaskNode {
    pub fn new(id: usize, op: OperationType, deps: Vec<NodeId>, input: String, priority: u8) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        for dep in &deps {
            hasher.update(&dep.0.to_le_bytes());
        }
        let hash_bytes = hasher.finalize();
        let state_hash = u64::from_le_bytes(hash_bytes[0..8].try_into().unwrap());

        Self {
            id: NodeId(id),
            operation: op,
            dependencies: deps,
            input_data: input,
            output_data: None,
            state: TaskState::Created,
            state_hash,
            priority,
        }
    }
}

pub struct DagScheduler {
    pub nodes: HashMap<NodeId, TaskNode>,
    cache: Arc<Mutex<HashMap<u64, String>>>,
}

impl Default for DagScheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl DagScheduler {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn add_node(&mut self, node: TaskNode) {
        self.nodes.insert(node.id, node);
    }

    pub fn execute(&mut self) -> Result<(), SchedulerError> {
        let mut in_degree: HashMap<NodeId, usize> = HashMap::new();
        let mut adj: HashMap<NodeId, Vec<NodeId>> = HashMap::new();

        for (&id, node) in &self.nodes {
            in_degree.entry(id).or_insert(0);
            for &dep in &node.dependencies {
                adj.entry(dep).or_default().push(id);
                *in_degree.entry(id).or_insert(0) += 1;
            }
        }

        let mut queue: VecDeque<NodeId> = VecDeque::new();
        for (&id, &deg) in &in_degree {
            if deg == 0 {
                queue.push_back(id);
            }
        }

        // Sort by priority (higher priority first)
        let mut ready_nodes: Vec<NodeId> = queue.into_iter().collect();
        ready_nodes.sort_by_key(|id| {
            if let Some(node) = self.nodes.get(id) {
                std::cmp::Reverse(node.priority)
            } else {
                std::cmp::Reverse(0)
            }
        });
        let mut queue: VecDeque<NodeId> = ready_nodes.into();

        let mut executed_count = 0;
        let total_nodes = self.nodes.len();

        while let Some(id) = queue.pop_front() {
            executed_count += 1;
            
            // Check cache
            let state_hash = self.nodes.get(&id).unwrap().state_hash;
            let cached_result = {
                let cache_guard = self.cache.lock();
                cache_guard.get(&state_hash).cloned()
            };

            if let Some(result) = cached_result {
                let node = self.nodes.get_mut(&id).unwrap();
                node.output_data = Some(result);
                node.state = TaskState::Cached;
            } else {
                let node = self.nodes.get_mut(&id).unwrap();
                node.state = TaskState::Running;
                
                // Perform operation
                let output = match &node.operation {
                    OperationType::Normalize => {
                        node.input_data.trim().to_string()
                    }
                    OperationType::Tokenize => {
                        node.input_data.split_whitespace().collect::<Vec<&str>>().join("|")
                    }
                    OperationType::Transliterate | OperationType::Custom(_) => {
                        node.input_data.to_uppercase()
                    }
                };
                
                node.output_data = Some(output.clone());
                node.state = TaskState::Completed;
                
                // Write cache
                self.cache.lock().insert(state_hash, output);
            }

            // Propagate and unlock dependents
            if let Some(neighbors) = adj.get(&id) {
                for &nbr in neighbors {
                    if let Some(deg) = in_degree.get_mut(&nbr) {
                        *deg -= 1;
                        if *deg == 0 {
                            queue.push_back(nbr);
                        }
                    }
                }
            }
        }

        if executed_count != total_nodes {
            return Err(SchedulerError::CyclicDependency);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dag_scheduler_execution() {
        let mut scheduler = DagScheduler::new();

        // Node 1: Normalize input
        let n1 = TaskNode::new(1, OperationType::Normalize, vec![], "  भारत  ".to_string(), 10);
        // Node 2: Tokenize normalized input (depends on Node 1)
        let n2 = TaskNode::new(2, OperationType::Tokenize, vec![NodeId(1)], "भारत".to_string(), 5);

        scheduler.add_node(n1);
        scheduler.add_node(n2);

        assert!(scheduler.execute().is_ok());
        
        let n1_res = scheduler.nodes.get(&NodeId(1)).unwrap();
        assert_eq!(n1_res.output_data.as_deref(), Some("भारत"));
        assert_eq!(n1_res.state, TaskState::Completed);

        let n2_res = scheduler.nodes.get(&NodeId(2)).unwrap();
        assert_eq!(n2_res.output_data.as_deref(), Some("भारत"));
    }

    #[test]
    fn test_cyclic_dependency() {
        let mut scheduler = DagScheduler::new();
        let n1 = TaskNode::new(1, OperationType::Normalize, vec![NodeId(2)], "A".to_string(), 1);
        let n2 = TaskNode::new(2, OperationType::Normalize, vec![NodeId(1)], "B".to_string(), 1);
        scheduler.add_node(n1);
        scheduler.add_node(n2);

        assert!(matches!(scheduler.execute(), Err(SchedulerError::CyclicDependency)));
    }
}
