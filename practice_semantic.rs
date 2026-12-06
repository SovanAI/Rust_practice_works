fn main()
{
    println!("Here is the new seassion for the rust ");

    let name = String :: from("Sovan");  // taking arguments as string 
    let clone = name.clone() ;
    println!("Here is the clone of the name: {clone}"); 
    println!("Here is the actually variable:  {name}");
}