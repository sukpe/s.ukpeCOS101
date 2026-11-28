use std::fs::File;
use std::io;
use std::io::Read;

fn show_file(file_name: &str) {
    let mut file = File::open(file_name).expect("could not open file");
    let mut contents = String::new();
    file.read_to_string(&mut contents).expect("could not read file");
    println!("{}", contents);
}

fn password()->String{
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        let pass = input.trim();
        return pass.to_string()}

fn back() {
    loop {
        println!("If you made it here by mistake Enter '1' if not Enter '0'");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        let choice: u8 = match input.trim().parse(){
            Ok(num) => num,
            Err(_) => {println!("Ensure enter a value"); continue;}
        };

         match choice{
                0 => {println!("Choice Taken, You may proceed."); break;}
                1 => {println!("Alright lets go back"); main(); break;}
                _=> {println!("Invalid. Please try again"); continue;}
            }
        }}


fn administrator() {
    back();
    println!("Welcome admin kindly input the password in order to view the SQL file");
 let mut count = 0;
 loop{
    if password() == "Post_Ad-min=SQL"{
      println!("Administrator Logged in \nGet the Database ");show_file("globacom_dbase.sql");
                break;}
                else{
            if count > 3{backby_force(); break;}else{if count == 3{back(); count += 1;}else{count+=1};  
                        println!("Incorrect Password. Please input the correct password \nYou have entered {} Incorrect Password. \nYou have {} attempts left.",count,5-count);}
            continue;    
    }
 }
}


fn project_manager() {
     back();
     println!("Welcome to the project managment terminal, Kindly enter the password in order to view the SQL file");
 let mut count = 0;
 loop{
       if password() == "Post_P-MaNagE=SQL"{
        println!("Project Manager Logged in \nFetching the File");show_file("project_tb.sql");
                break;}else{
                if count == 5{back()}else{count+=1};  
               println!("Incorrect Password. Please input the correct password \nYou have entered {} Incorrect Password.",count,);
                continue;}
            }
 }




fn employee() {
     back();
     println!("For members of staff, Kindly enter the password in order to view the SQL file");
 let mut count =0;
 loop{
      if password() == "GLO_Staff=SQL" {println!("An Employee Logged in \nGetting table");  show_file("staff_tb.sql");
                break;}else{println!("Incorrect Password. Please input the correct password \nYou have entered {} Incorrect Password.",count,); if count == 5{back()}else{count+=1};  
                continue;}
            }
  }


fn customer() {
     back();
     println!("To view this table, Kindly enter the password in order to view the SQL file");
 let mut count = 0;
 loop{if password() == "Globacom"{println!("Logining in \nGetting table"); show_file("customers_tb.sql");
                break;}else{println!("Incorrect Password. Please input the correct password \nYou have entered {} Incorrect Password.",count,); if count == 5{back()}else{count+=1};  
                continue;}
            }
  }

    


fn vendor() {
    back();
    let mut count  = 0;
    println!("Welcome Member of the Data&plans dept, Kindly enter the password in order to view the SQL file");
 loop{if password() == "GLobacom"{println!("A Vendor Logged in \nGetting table"); show_file("dataplan_tb.sql");
                break;}else {println!("Incorrect Password. Please input the correct password \nYou have entered {} Incorrect Password. You have {} tries remaining",count,5-count); if count == 5{back()}else{count+=1};  
                continue;}
            }
  }
    


fn main() {
    println!("Globacom Database Structure");
    println!("1. Administrator");
    println!("2. Project manager");
    println!("3. Staff");
    println!("4. Customer");
    println!("5. Vendor");
    println!("Enter your role's number:");

    loop{
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        let role: u8 = match input.trim().parse(){
            Ok(num) => num,
            Err(_) =>{println!("Invalid Enter the value again please.");
            continue;}

        };
    
      match role {
            1 => {administrator();
                break;},
            2 => {project_manager();
                break;},
            3 => {employee();
                break},
            4 => {customer();
                break;},
            5 => {vendor();
                break;},
            _ => {println!("Invalid role number");
            continue;},
        } 

        
    }
}

fn backby_force(){
    println!("Dear User for consistent attempts to enter the Adminportal it has hereby been locked till another run. \nFor Security reasons Kindly contact our admin and managment department to clear out all issues.");
     println!("Globacom Database Structure");
    println!("1. -------------");
    println!("2. Project manager");
    println!("3. Staff");
    println!("4. Customer");
    println!("5. Vendor");
    println!("Enter your role's number:");

    loop{
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        let role: u8 = match input.trim().parse(){
            Ok(num) => num,
            Err(_) =>{println!("Invalid Enter the value again please.");
            continue;}

        };
    
      match role {
            1 => {println!("Contact our managers to use this service. Thank you.");
                continue;},
            2 => {project_manager();
                break;},
            3 => {employee();
                break},
            4 => {customer();
                break;},
            5 => {vendor();
                break;},
            _ => {println!("Invalid role number");
            continue;},
        } 

        
    }
        

    
}