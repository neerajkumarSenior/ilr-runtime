// ILR Scheduler Usage Example
// यह example दिखाता है कि ILR Scheduler को कैसे use करें

use ilr_scheduler::{DagScheduler, TaskNode, OperationType, NodeId};

fn main() {
    println!("=== ILR Scheduler Usage Example ===\n");

    // DAG Scheduler बनाएं
    let mut scheduler = DagScheduler::new();

    println!("Creating a pipeline with dependent tasks...\n");

    // Task 1: Normalize input text
    let task1 = TaskNode::new(
        1,
        OperationType::Normalize,
        vec![],
        "  भारत  ".to_string(),
        10, // priority
    );

    // Task 2: Tokenize normalized text (depends on Task 1)
    let task2 = TaskNode::new(
        2,
        OperationType::Tokenize,
        vec![NodeId(1)],
        "भारत".to_string(),
        5, // priority
    );

    // Task 3: Transliterate text (depends on Task 2)
    let task3 = TaskNode::new(
        3,
        OperationType::Transliterate,
        vec![NodeId(2)],
        "भारत".to_string(),
        8, // priority
    );

    scheduler.add_node(task1);
    scheduler.add_node(task2);
    scheduler.add_node(task3);

    println!("Tasks added to scheduler:");
    println!("  - Task 1: Normalize (priority: 10)");
    println!("  - Task 2: Tokenize (depends on Task 1, priority: 5)");
    println!("  - Task 3: Transliterate (depends on Task 2, priority: 8)");
    println!();

    // Execute the pipeline
    match scheduler.execute() {
        Ok(_) => {
            println!("✓ Pipeline executed successfully!\n");

            let result1 = scheduler.nodes.get(&NodeId(1)).unwrap();
            println!("Task 1 (Normalize):");
            println!("  Input: \"  भारत  \"");
            println!("  Output: {:?}", result1.output_data);
            println!("  State: {:?}", result1.state);
            println!();

            let result2 = scheduler.nodes.get(&NodeId(2)).unwrap();
            println!("Task 2 (Tokenize):");
            println!("  Input: \"भारत\"");
            println!("  Output: {:?}", result2.output_data);
            println!("  State: {:?}", result2.state);
            println!();

            let result3 = scheduler.nodes.get(&NodeId(3)).unwrap();
            println!("Task 3 (Transliterate):");
            println!("  Input: \"भारत\"");
            println!("  Output: {:?}", result3.output_data);
            println!("  State: {:?}", result3.state);
        }
        Err(e) => {
            println!("✗ Error: {}", e);
        }
    }

    println!("\n=== Key Features ===");
    println!("- DAG (Directed Acyclic Graph) based execution");
    println!("- Automatic dependency resolution");
    println!("- Priority-based task scheduling");
    println!("- Result caching for performance");
    println!("- Cyclic dependency detection");
}
