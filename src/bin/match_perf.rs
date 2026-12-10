

enum Event{
    Ping { seq: u64, priority: u8 },
    DataChunk { id: u32, payload: String, priority: u8 },
    Resize { width: u32, height: u32 },
    Shutdown { reason: String },
}


let mut score: u64 = 0;

fn process_event(event: &Event)
{
        match event {
            Event::Ping{seq, priority} => {
                if priority > 5 {
                    score += 2*seq;
                } else {
                    score += 2*seq;
                }
                    
            },
            Event::DataChunk{id, payload, priority} => {}
            Event::Resize{width, height} => {}
            Event::Shutdown{reason} => {}
        }
}    

fn main() {

    // let mut messwerte: [i32; 6] = [-1; 6];
    // messwerte[2] = MAX_PUNKTE as i32;

    let events: [Event; 6] = [
        Event::Ping { seq: 4, priority: 5},
        Event::DataChunk { id: 489302, payload: "payload".to_owned(), priority: 1},
        Event::Resize { width: 22, height: 43},
        Event::Shutdown { reason: "Grid Failure!".to_owned() },
        Event::DataChunk { id: 489302, payload: "payload".to_owned(), priority: 1},
        Event::Resize { width: 22, height: 43},
        ];


    process_event(&events[0]);
    
    // let mut event: Event;
    // for event in events {
    //     process_event(event);
    // }
    
}

