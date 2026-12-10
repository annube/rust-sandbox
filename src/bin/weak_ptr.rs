use std::sync::{Arc, Weak, Mutex};

struct Node {
    name: String,
    // Eine schwache Referenz auf den Parent, um Endlos-Zyklen (Memory Leaks) zu verhindern
    parent: Mutex<Weak<Node>>,
}

fn main() {


    // 2. Erstelle einen "Child"-Node und gib ihm eine schwache Referenz auf den Parent
    let child = Arc::new(Node {
        name: "Worker-Thread-1".to_string(),
        parent: Mutex::new(Weak::new()),
    });

    
    {
    // 1. Erstelle einen starken "Parent"-Node
        let parent = Arc::new(Node {
            name: "Root-Server".to_string(),
            parent: Mutex::new(Weak::new()),
        });

        let mut parent_lock = child.parent.lock().unwrap();
        *parent_lock = Arc::downgrade(&parent);
    }

    // 3. Vom Child aus auf den Parent zugreifen:
        // .upgrade() gibt ein Option<Arc<Node>> zurück
    let parent_lock = child.parent.lock().unwrap();

    if let Some(strong_parent) = parent_lock.upgrade() {
        println!("Child '{}' kennt seinen Parent: '{}'", child.name, strong_parent.name);
    } else {
        println!("Der Parent existiert nicht mehr!");
    }

}
