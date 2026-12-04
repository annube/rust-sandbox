use std::sync::{Arc, Weak};
use std::thread;
use std::time::Duration;

struct Node {
    name: String,
    // Eine schwache Referenz auf den Parent, um Endlos-Zyklen (Memory Leaks) zu verhindern
    parent: Option<Weak<Node>>,
}

fn main() {
    // 1. Erstelle einen starken "Parent"-Node
    let parent = Arc::new(Node {
        name: "Root-Server".to_string(),
        parent: None,
    });

    // 2. Erstelle einen "Child"-Node und gib ihm eine schwache Referenz auf den Parent
    let child = Arc::new(Node {
        name: "Worker-Thread-1".to_string(),
        parent: Some(Arc::downgrade(&parent)), // .downgrade() erzeugt Weak<Node>
    });

    // 3. Vom Child aus auf den Parent zugreifen:
    if let Some(weak_parent) = &child.parent {
        // .upgrade() gibt ein Option<Arc<Node>> zurück
        if let Some(strong_parent) = weak_parent.upgrade() {
            println!("Child '{}' kennt seinen Parent: '{}'", child.name, strong_parent.name);
        } else {
            println!("Der Parent existiert nicht mehr!");
        }
    }
}
