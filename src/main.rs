use rand::distributions::Uniform;
use rand::{thread_rng, Rng};
use std::env;


const CHARSET: &str = concat!(
    "abcdefghijkmnpqrstuvwxyz",
    "ABCDEFGHJKLMNPQRSTUVWXYZ",
    "23456789", 
);


fn main() {

    // default length
    let mut length: usize = 20;
    
    // if there is a command line argument parse it 
    // and use the value as length
    if let Some(arg1) = env::args().nth(1){
        length = arg1.parse().unwrap_or_else(|_| {
            eprintln!("Usage: passgen [length]");
            std::process::exit(1);
            
        });
    }

    let pw = generate_safari_like(length);
    println!("{}", pw);

}

fn generate_safari_like(total_len: usize) -> String {
    let mut rng = thread_rng();
    let dist = Uniform::from(0..CHARSET.len());
    let group_size = 5;
    
    let mut result = String::new();
    let mut remaining = total_len;
    let mut first = true;


    while remaining > 0 {
        if !first {
            result.push('-');
        }
        first = false;

        let this_group = remaining.min(group_size);

        for _ in 0..this_group {
            let idx = rng.sample(&dist);
            result.push(CHARSET.as_bytes()[idx] as char);

        }

        remaining -= this_group;

    }

    result
}

