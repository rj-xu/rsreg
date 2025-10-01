mod crypto;
mod field;
mod mask;
mod reg;

fn main() {
    print!("hello world\n");
    let a = crypto::CONFIG.event_en();
    println!("event_en: {}", a);
    let b = crypto::CONFIG.event_id();
    println!("event_id: {}", b);
}
