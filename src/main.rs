
use std::{cmp::Ordering, io};

mod utils; // here the utils is the file and we are importing it has a module 
use rand::Rng;
use utils::greet; // using the use method we extracting the greet function which excepts the parameters and in main funtion we call it the function

fn main() {

        println!("Guess the number");
        let secret_number = rand::thread_rng().gen_range(1..=100); // here we are generating the secret number
    loop {

        greet("Vinod");

        println!("please input your guess");

        let mut guess: String = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        print!("You guessed :{guess}");

        match  guess.cmp(&secret_number) {
            Ordering::Greater => println!("To greater"),
            Ordering::Less => println!("To less"),
            Ordering::Equal => {
                println!("You won");
                break;
            }
        }
    }
}

// here we are importing or using the standard input output library we are just briging it in the scope
// the use std::io here we are using this for shorthand purpose the std is a standard library and input and output are the modules in it
// is it same as the js import fs from "fs"; // no both have diff meanings .. in js we installing or loading the packages
// but in the rust it does not install the or load the code is complied in standard library

// if we have not imported this means we have to do std::io::stdin(); but if we use them io::stdin();

//Note :- rust has set of items defined in the standard library these are know has preludes , if want any modules or the librarys that are not in the standard library then we have to bring them explicitly using the use method

// think of the use method as like importing suppose think we have a file called utils.rs and has a function greet and returns a value if we have to import this function first we have declare the file as a mod ,mod utils now this module has a greet function if we have to get that greet function use utils::greet ; this like we can import a function for other modules

// here we are creating a variable called guess by default the rust variables are immutable once we assign the value we can't change the value if we want to change the value then we have to include here mut which is mutable : and we can assign the type of variable here if we have not assigned the type of variable by default it infer's based on the value , if we want to create a string value then we have to use the String::new() now we have to read the input for the user typed string so we use the io::stdin() stdin which has a method read_line(here the user entered input were we want to add &mut guess) means we are telling that the & is the reference and mut the variable is mutable and assigining the guess variable to it

// String::new() here it is used to create a string with growable type an empty string is created which is growable using the read_line() it waits for the user to enter anything here basically if the user types 42 and press enter it includes 42\n also

// okay now we discuss about why we used the & and mut here when we are passing it to the read_line function
// if we just pass the guess variable to the read_line function we loose the ownership we can't use that variable again the ownership has moved up
// if we pass just &guess we have give only read access not write access but we will have the ownership later we can use that variable
// if we pass &mut guess to the read_line function we are telling that is mutable and i have passed the reference here so what changes you make to it i can access that value and i have the ownership to it

// Note important thing read_line() is designed to add or append the contents or values it doesnot overwrites the content

// suppose think String :: new () here the user first types hello after it types the world it does not overwrites the hello instead of it add to the end of the variable so that the variable can have the old values

// examples
// let guess : String = String::from("start:"); // here the first it has the start values
// println!("before input : {}" , guess);
// read_line(&mut guess) // when the user types the maggie then whole values it has have is "start" : "maggie";
// printlm!("after input : {}" , guess);
