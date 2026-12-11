use crc32fast::hash;
use rand_mt::{Mt64};
use std::time::Instant;

#[derive(Clone)]

enum Event {
    Ping {
        seq: u64,
        priority: u8,
    },
    DataChunk {
        id: u32,
        payload: Option<String>,
        priority: u8,
    },
    Resize {
        width: u32,
        height: u32,
    },
    Shutdown {
        reason: Option<String>,
    },
}


fn consume_string(string: String) -> u64
{
    hash(string.into_bytes().as_slice()) as u64 % 79
}

fn consume_reason(string: String) -> u64
{
    string.len() as u64
}

fn process_event(event: & mut Event) -> u64 {
    match event {
        Event::Ping { seq, priority } => {
            if *priority > 5 {
                2 * (*seq)
            } else {
                *seq
            }
        }
        Event::DataChunk {
            id,
            payload,
            priority,
        } if *priority >=3 && payload.is_some() && payload.as_ref().is_some_and(|s| s.len() > 4) => {
            if let Some(owned_payload) = payload.take() {
                consume_string(owned_payload) + (*id as u64)
            } else {
                (*id / 2) as u64
            }

        }
        Event::DataChunk {
            id,
            payload,
            ..
        } => {
            payload.as_ref().map_or(0, |p| p.len() as u64 + *id as u64  )
        }
        Event::Resize { width, height } if *width == 0 || *height == 0 => {1 as u64}
        Event::Resize { width, height }  => { ((*width as u64) * (*height
     as u64)) & 0xFFFF }
        Event::Shutdown { reason } => {
            if let Some(owned_reason) = reason.take() {
                consume_reason(owned_reason)
            } else
            {
                33
            }
        }
        
    }
}

const NUM_EVENTS: u32 = 1000000;


use rand_core::Rng;

fn next_idx<R: Rng>(rng: &mut R, len: usize) -> usize {
    assert!(len > 0, "len must be > 0");
    let n = u32::try_from(len).expect("len fits in u32");
    let max_multiple = (u32::MAX / n) * n;

    loop {
        let r = rng.next_u32();
        if r < max_multiple {
            return (r % n) as usize;
        }
    }
}


fn main() {

    let events: [Event; 6] = [
        Event::Ping {
            seq: 4,
            priority: 5,
        },
        Event::DataChunk {
            id: 489302,
            payload: Some("payload".to_owned()),
            priority: 1,
        },
        Event::Resize {
            width: 22,
            height: 43,
        },
        Event::Shutdown {
            reason: Some("Grid Failure!".to_owned()),
        },
        Event::DataChunk {
            id: 9393929,
            payload: Some("payload".to_owned()),
            priority: 1,
        },
        Event::Resize {
            width: 22,
            height: 43,
        },
    ];

    
    let mut mt = Mt64::new(0x14_12_1546_u64);


    for _ in 0..10 {
        let test_num = mt.next_u32();
        println!("{test_num}")
    }

    
    let mut score: u64 = 0;


    let start = Instant::now();
    
    for _ in 0..NUM_EVENTS {
        let mut event = events[next_idx(&mut mt, events.len())].clone();
        score += process_event(&mut  event);
    }

    let elapsed = start.elapsed();

    println!("final score: {score}");
    println!("elapsed time: {:?} ({} ns)", elapsed, elapsed.as_nanos());

}
