fn variable_print(name: &String) {
    let your_name = name.clone();
    println!("{}", your_name);
}

fn main() {
    let name = String::from("Sovan");
    variable_print(&name);
}