use std::io;
fn main() {
    let mut numbers = Vec::new();
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        match input.trim().parse() {
            Ok(n) =>{
                if n==-1 {break;}
                numbers.push(n)
            }
            Err(_) => {
                println!("NON");
                return;
            }
        }
    }
    print!("{}", numbers.iter().sum::<i32>());
}
