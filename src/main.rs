use std::io;
use std::process;

fn input()-> Vec<(i32,i32,i32)>{
    let mut vec = vec![(0,0,0),(0,0,0),(0,0,0)];
    println!("Enter amount of gold, silver and gems in 3 vaults : ");
    for i in &mut vec{
        
        let mut gold = String::new();
        let mut silver = String::new();
        let mut gem = String::new();

        println!("Enter gold: ");
        io::stdin().read_line(&mut gold);
        println!("Enter silver: ");
        io::stdin().read_line(&mut silver);
        println!("Enter gems: ");
        io::stdin().read_line(&mut gem);
        
        i.0 = gold.trim().parse().expect("Invalid Number!");
        i.1 = silver.trim().parse().expect("Invalid Number!");
        i.2 = gem.trim().parse().expect("Invalid Number!");
        
        
        
    }
    return vec
    
}
fn total_value(vault:&Vec<(i32,i32,i32)>) ->i32{
    let mut total = 0;
    for i in vault{
        if i.0==0&&i.1==0&&i.2==0{
            process::exit(0);
        }
        total += 10*i.0;
        total += 5*i.1;
        total += 20*i.2;
        
    }
    return total
}
fn console(){
    let vec = input();
    println!("The total vault value is {}",total_value(&vec));
}

fn main() {
    console()
}
