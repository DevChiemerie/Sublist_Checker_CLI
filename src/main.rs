fn is_sublist(a: &Vec<i32>, b: &Vec<i32>) -> bool {
    if a.is_empty() {
        return true;
    }
    if a.len() > b.len() {
        return false;
    }
    for i in 0..=(b.len() - a.len()) {
        if &b[i..i + a.len()] == a.as_slice() {
            return true;
        }
    }
    false
}
fn main() {
    println!("Welcome! This program helps you compare two lists of numbers.");
    println!(
        "Please provide two lists of numbers separated by a semicolon (each number should be seperated by comma)."
    );
    println!("Example: 1, 2, 3 ; 1, 2, 3, 4, 5");
    println!("Type 'exit' anytime to quit.\n");

    loop {
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        if input.trim().eq_ignore_ascii_case("exit") {
            break;
        }
        let lists: Vec<&str> = input.trim().split(';').collect();
        if lists.len() != 2 {
            println!("Please provide exactly two lists separated by a semicolon.");
            continue;
        }
        let a: Vec<i32> = lists[0]
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        let b: Vec<i32> = lists[1]
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        if a == b {
            println!("list A is equal to list B");
        } else if is_sublist(&a, &b) {
            println!("list A is a sublist of list B");
        } else if is_sublist(&b, &a) {
            println!("list A is a superlist of list B");
        } else {
            println!("list A is not equal to list B");
        }
    }
}
