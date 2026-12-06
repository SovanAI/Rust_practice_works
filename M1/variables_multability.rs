static GLOBAL_NAME: &str = "Sovan Rajbanshi"   ;
// using the static variable this GLOBAL_NAME variable stores in PERMANENT address

static GLOBAL_AGE: i32 = 20 ;

// to declare to store some variables in permanet adderess we use this global function 
// OS stores the the variables in Permanet adderess using the static fucntion 

static GLOBAL_VARIABLE:  u32 = 10 ; // basically u32 used to store the +ve side of address

fn main ()
{   
    let var = "Trisha Sarkar";

    println!("Hey {} loves {} for {} years" , GLOBAL_NAME , var , GLOBAL_AGE);   // using the let variable we store it in temporary memory

    println!("This is the gobal variable value {}", GLOBAL_VARIABLE);

    // here is the var variable is stored in the stack [] memory


}