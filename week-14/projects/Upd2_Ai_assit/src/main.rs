use std::fs::File;
use std::io;
use std::io::Read;

fn show_file(file_name: &str) {
    let mut file = File::open(file_name).expect("could not open file");
    let mut contents = String::new();
    file.read_to_string(&mut contents).expect("could not read file");
    println!("{}", contents);
}

fn password() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    let pass = input.trim();
    return pass.to_string();
}

fn back() -> bool {
    loop {
        println!("If you made it here by mistake Enter '1' if not Enter '0'");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        let choice: u8 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Ensure enter a value");
                continue;
            }
        };

        match choice {
            0 => {
                println!("Choice Taken, You may proceed.");
                return false;
            }
            1 => {
                println!("Alright lets go back");
                return true;
            }
            _ => {
                println!("Invalid. Please try again");
                continue;
            }
        }
    }
}

fn check(secret: &str) -> u8 {
    let mut count = 0;
    loop {
        if password() == secret {
            return 1;
        }
        count += 1;
        println!(
            "Incorrect Password. Please input the correct password \nYou have entered {} Incorrect Password. \nYou have {} attempts left.",
            count,
            5 - count
        );
        if count == 5 {
            return 2;
        }
    }
}

fn lock() -> bool {
    println!("This terminal has been locked till another run. \nFor Security reasons Kindly contact our admin and managment department to clear out all issues.");
    return true;
}

fn locked_notice() {
    println!("This portal is locked till another run. \nContact our managers to use this service. Thank you.");
}

fn administrator() -> u8 {
    if back() {
        return 0;
    }
    println!("Welcome admin kindly input the password in order to view the SQL file");
    let result = check("Post_Ad-min=SQL");
    if result == 1 {
        println!("Administrator Logged in \nGet the Database ");
        show_file("globacom_dbase.sql");
    }
    return result;
}

fn project_manager() -> u8 {
    if back() {
        return 0;
    }
    println!("Welcome to the project managment terminal, Kindly enter the password in order to view the SQL file");
    let result = check("Post_P-MaNagE=SQL");
    if result == 1 {
        println!("Project Manager Logged in \nFetching the File");
        show_file("project_tb.sql");
    }
    return result;
}

fn employee() -> u8 {
    if back() {
        return 0;
    }
    println!("For members of staff, Kindly enter the password in order to view the SQL file");
    let result = check("GLO_Staff=SQL");
    if result == 1 {
        println!("An Employee Logged in \nGetting table");
        show_file("staff_tb.sql");
    }
    return result;
}

fn customer() -> u8 {
    if back() {
        return 0;
    }
    println!("To view this table, Kindly enter the password in order to view the SQL file");
    let result = check("Globacom");
    if result == 1 {
        println!("Logining in \nGetting table");
        show_file("customers_tb.sql");
    }
    return result;
}

fn vendor() -> u8 {
    if back() {
        return 0;
    }
    println!("Welcome Member of the Data&plans dept, Kindly enter the password in order to view the SQL file");
    let result = check("GLobacom");
    if result == 1 {
        println!("A Vendor Logged in \nGetting table");
        show_file("dataplan_tb.sql");
    }
    return result;
}

fn main() {
    let mut admin_lock = false;
    let mut project_lock = false;
    let mut staff_lock = false;
    let mut customer_lock = false;
    let mut vendor_lock = false;

    loop {
        println!("Globacom Database Structure");
        if admin_lock {
            println!("1. -------------");
        } else {
            println!("1. Administrator");
        }
        if project_lock {
            println!("2. -------------");
        } else {
            println!("2. Project manager");
        }
        if staff_lock {
            println!("3. -------------");
        } else {
            println!("3. Staff");
        }
        if customer_lock {
            println!("4. -------------");
        } else {
            println!("4. Customer");
        }
        if vendor_lock {
            println!("5. -------------");
        } else {
            println!("5. Vendor");
        }
        println!("Enter your role's number:");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        let role: u8 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid Enter the value again please.");
                continue;
            }
        };

        match role {
            1 => {
                if admin_lock {
                    locked_notice();
                    continue;
                }
                let result = administrator();
                if result == 2 {
                    admin_lock = lock();
                }
                if result == 1 {
                    break;
                }
            }
            2 => {
                if project_lock {
                    locked_notice();
                    continue;
                }
                let result = project_manager();
                if result == 2 {
                    project_lock = lock();
                }
                if result == 1 {
                    break;
                }
            }
            3 => {
                if staff_lock {
                    locked_notice();
                    continue;
                }
                let result = employee();
                if result == 2 {
                    staff_lock = lock();
                }
                if result == 1 {
                    break;
                }
            }
            4 => {
                if customer_lock {
                    locked_notice();
                    continue;
                }
                let result = customer();
                if result == 2 {
                    customer_lock = lock();
                }
                if result == 1 {
                    break;
                }
            }
            5 => {
                if vendor_lock {
                    locked_notice();
                    continue;
                }
                let result = vendor();
                if result == 2 {
                    vendor_lock = lock();
                }
                if result == 1 {
                    break;
                }
            }
            _ => {
                println!("Invalid role number");
                continue;
            }
        }
    }
}