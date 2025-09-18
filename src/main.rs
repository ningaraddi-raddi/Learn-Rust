// fn main(){
//     //printing hello world in the rust 
//     println!("hello world");

//     //let is used to declare the variables in rust and generally it is immutable but if we want to make it mutable we can use mut keyword
//     let mut x :i32=5;
//     println!("The value of x is:{}",x);
//     let x=10;
//     println!("The value of x is:{}",x);
//     //variables in the rust
//     let name="Abhishek";
//     let age=22;
//     let is_admin=false;

//     println!("Name:{}\n Age:{}\n Is Admin:{}",name,age,is_admin);


//     //Constant variables are used to store values that never change.
//     //Another thing about constants, is that it is considered good practice to declare them with uppercase.
//     //It is not required, but useful for code readability and common for Rust programmers:




//     const Z:f64=3.14;
//     println!("the value of pi is:{}",Z);
// }





// fn main(){
//     //if else in rust
//     let age=18;
//     if age<18{
//         println!("you are not eligible to vote");
//     }
//     else{
//         println!("you are eligible to vote");
//     }
// }



//loops in rust
//3 types of loops in rust 
    //1. loop
    //2. while
    //3. for

//loop => this will never end until we use break statement
// fn main(){
//     let mut count=0;
//     loop{
//         count+=1;
//         println!("the value of count is:{}",count);
//         if count==5{
//             break;
//         }
//     }
// }


//while loop
// fn main(){
//     let mut count=0;
//     while count<=5{
//         println!("the value of the count is:{}",count);
//         count+=1;
//     }
// }



//for loop
// fn main(){
//     for i in 1..=6{
//         println!("the value of i is:{}",i);
//     }
// }



//functions
// fn main(){
//     greet("Abhishek");

// }
// fn greet(name:&str){
//     println!("hello,{}",name);
//     let sum=add(5,56);
//     println!("{}", sum);
// }

// //function with return type
// fn add(a:i32,b:i32)->i32{
//     return a+b;
// }



// Scope refers to where a variable is allowed to be used.

// A variable only lives inside the block where it was created. A block is anything inside curly braces { }.

// fn main(){
//     let x=5;
//     let x=10;
//     println!("the value of x is:{}",x);

    

// }




//strings in rust
// fn main(){
//     let mut greeting = String::from("Hello");
//     greeting.push_str(" World");
//     println!("{}", greeting); // Hello World
//     let mut text1=String::from("Abhishek");
//     text1.push_str("Reddy");
//     println!("{}",text1);
//     print!("{}",text1.len())
// }

// 



//Rust ownership
// fn main(){
//     let a=String::from("Abhishek");
//     let b=a.clone();

//     // println!("{}",a); this wont work now owner is b
//     // println!("{}",b); this works

//     //if i want to use the value of a then i have to clone it 
//     println!("{}",a);
//     println!("{}",b);
// }






// Borrowing and References
// Sometimes you want to use a value without taking ownership of it.

// Rust lets you do this using a reference - this is called borrowing:

// What is a Reference?
// A reference lets you look at a value without owning it. You create a reference using the & symbol:

// Example
// let a = String::from("Hello");
// let b = &a;

// println!("a = {}", a);
// println!("b = {}", b);
// Since b is only borrowing the value, a still owns it.

// Mutable References
// If you want to change a value through a reference, you need to make the reference mut:

// Example
// let mut name = String::from("John");
// let name_ref = &mut name;
// name_ref.push_str(" Doe");

// println!("{}", name_ref); // John Doe
// Note: You can only have one mutable reference to a value at a time!








//data structures
//1.Arrays
fn main(){
    //   let arr=["apple","banana","orange"];
    //   println!("fruit at index 1 is {}",arr[1]);

    //2.vectors
//     let mut fruits=vec!["apple","banana","orange"];
//     fruits.push("Graphes");
//     // for i in 0..fruits.len(){
//     //     println!("{}",fruits[i]);
//     // }
//     //borrow using reference
//     for fruit in &fruits{
//         println!("{}",fruit);
//     }
// }



// 2.Tuples
// A tuple can hold multiple values of different types. It is useful when grouping different types together.

// You access tuple elements using a dot and an index number, like person.1, etc:

// Example
// let person = ("John", 30, true);
// println!("Name: {}", person.0);
// println!("Age: {}", person.1);
// println!("Is active: {}", person.2);




//3.Hashmaps

// A HashMap stores key-value pairs. It lets you look up a value using a key.

// To use HashMap, you must import it from the standard library.

// Example
// // Import HashMap
// use std::collections::HashMap;

// fn main() {
//   let mut capitalCities = HashMap::new();
//   capitalCities.insert("France", "Paris");
//   capitalCities.insert("Japan", "Tokyo");

//   println!("Capital of Japan is {}", capitalCities["Japan"]);
// }












//struct
// A struct (short for "structure") is a custom data structure that lets you group related values together.

// You can think of a struct like a mini-database for one thing, like a person with a name and age.

// Create a Struct
// You define a struct using the struct keyword and place the fields (variables) inside:

// Example
// struct Person {
//   name: String,
//   age: u32,
//   can_vote: bool,
// }
// Once you have a struct, you can create an object of it.

// Then, you can access the fields of the struct using dot syntax (.):

// Example
// // Create a Struct called Person
// struct Person {
//   name: String,
//   age: u32,
//   can_vote: bool,
// }

// // Create a Person object
// let user = Person {
//   name: String::from("John"),
//   age: 35,
//   can_vote: true,
// };

// // Access and print the values
// println!("Name: {}", user.name);
// println!("Age: {}", user.age);
// println!("Can vote? {}", user.can_vote);
// Fields are similar to variables, but they belong to a struct. Since they are part of a larger structure (like Person or Car), they are called fields in Rust, not regular variables.

// Change a Field
// To change a value inside a struct, you must make the struct object mutable by using mut:

// Example
// struct Person {
//   name: String,
//   age: u32,
// }

// let mut user = Person {
//   name: String::from("John"),
//   age: 35,
// };

// user.age = 36; // Change value of age
// println!("Name: {}", user.name);
// println!("Updated age: {}", user.age);
// Why Use Structs?
// To group related data in a clean way
// To make your code easier to read and maintain
// To create real-world examples, like users, books, cars, etc.





// Enums
// An enum (short for "enumeration") is a way to define a type that can be one of a few different values.

// Each value in the enum is called a variant.

// Enums are useful when you want to represent a value that can only be one of a set of options - like days of the week, directions, or results like success and error.

// Create an Enum
// To create an enum, use the enum keyword and add a set of named values (variants) separated by commas:

// Example
// enum Direction {
//   Up,
//   Down,
//   Left,
//   Right,
// }
// To use the enum, create a variable and assign it one of the enum's variants (use :: to access a variant):

// Example
// enum Direction {
//   Up,
//   Down,
//   Left,
//   Right,
// }

// fn main() {
//   let my_direction = Direction::Up;
//   println!("We are going up!");
// }
// Match on Enum Values
// Enums work great with the match statement. You can run different code depending on which variant is used:

// Example
// enum Direction {
//   Up,
//   Down,
//   Left,
//   Right,
// }

// fn main() {
//   let my_direction = Direction::Left;

//   match my_direction {
//     Direction::Up => println!("Going up"),
//     Direction::Down => println!("Going down"),
//     Direction::Left => println!("Going left"),
//     Direction::Right => println!("Going right"),
//   }
// }
// Enums with Data
// Enum variants can also hold data. This is useful when each variant needs to store extra information:

// Example
// enum LoginStatus {
//   Success(String),
//   Error(String),
// }

// fn main() {
//   let result1 = LoginStatus::Success(String::from("Welcome, John!"));
//   let result2 = LoginStatus::Error(String::from("Incorrect password"));

//   match result1 {
//     LoginStatus::Success(message) => println!("Success: {}", message),
//     LoginStatus::Error(message) => println!("Error: {}", message),
//   }
// }
// Why Use Enums?
// To group related values into one type
// To make your code more readable and safe
// To handle different cases with match
