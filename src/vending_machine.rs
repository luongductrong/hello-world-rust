// LESSON 3
use std::io::{self, Write};

const PWORD: &str = "aZaZ";

pub fn run() {
    let slot1 = DrinkSlot::new(1, "Bottled Water", 10_000, 2);
    let slot2 = DrinkSlot::new(2, "Peach Tea", 25_000, 1);
    let slot3 = DrinkSlot::new(3, "Coffee", 30_000, 0);

    let mut machine = VendingMachine::new([slot1, slot2, slot3]);

    let mut step = StepMenu::Main;

    loop {
        match step {
            StepMenu::Main => {
                println!(
                    "\nWelcome, valued customer:\n  1. Top up\n  2. Refund change\n  3. View balance\n  4. View menu & Buy\n  <PassWord>. Close register & power off"
                );

                let Ok(input) = read_line_trimmed("Enter your choice: ") else {
                    println!("Oops. I'm on strike, try again later\n");
                    break;
                };

                match input.as_str() {
                    PWORD => {
                        machine.close();
                        break;
                    }
                    "1" => step = StepMenu::TopUp,
                    "2" => match machine.withdraw() {
                        Some(amount) => println!("Successfully withdrew {amount} VND"),
                        None => println!("Failed, you don't even have any money to withdraw"),
                    },
                    "3" => machine.view_balance(),
                    "4" => step = StepMenu::Drink,
                    _ => println!("Can you even read, honey?\n"),
                }
                continue;
            }
            StepMenu::Drink => {
                machine.view_menu();
                println!("    q. Back");

                let Ok(input) = read_line_trimmed("Enter your choice: ") else {
                    println!("Oops. I'm on strike, try again later\n");
                    break;
                };

                if input == "q" {
                    step = StepMenu::Main;
                    continue;
                }

                let drink_id: u8 = match input.parse() {
                    Ok(out) => out,
                    Err(_) => {
                        println!("Invalid choice");
                        continue;
                    }
                };

                match machine.buy_drink(drink_id) {
                    Ok((drink_name, remaining_balance)) => {
                        println!(
                            "Successfully bought {drink_name}\nRemaining balance is {remaining_balance} VND"
                        );
                        step = StepMenu::Main;
                    }
                    Err(err) => match err {
                        MachineError::NotFound { id } => {
                            println!("We don't carry item #{id} here, sweetie");
                        }
                        MachineError::OutOfStock { name } => {
                            println!("Oh, we're out of {name}, friend, please try another drink");
                        }
                        MachineError::NotEnoughMoney {
                            drink_price,
                            remaining_balance,
                        } => {
                            println!(
                                "Come on, top up more! This item costs {drink_price} VND, add at least {} VND more",
                                drink_price - remaining_balance
                            );
                        }
                        MachineError::Format(str) => {
                            println!("Error: {str}")
                        }
                    },
                }
                continue;
            }
            StepMenu::TopUp => {
                println!(
                    "\nWelcome rich folks, top up generously!\nEnter the amount to deposit or \"q\" to go back."
                );

                let Ok(input) = read_line_trimmed("Enter amount: ") else {
                    println!("Oops. I'm on strike, try again later\n");
                    break;
                };

                if input == "q" {
                    step = StepMenu::Main;
                    continue;
                }

                let input: u32 = match input.parse() {
                    Ok(out) => out,
                    Err(_) => {
                        println!("Invalid choice");
                        continue;
                    }
                };

                if input == 0 {
                    println!("Topping up 0 VND? Do you even want to pay, or are you broke?");
                    continue;
                }

                let Some((amount, new_balance)) = machine.top_up(input) else {
                    println!(
                        "Oops, we sell drinks, not launder money. Need the address of the nearest bank?"
                    );
                    continue;
                };

                println!("Successfully deposited {amount} VND, current balance is {new_balance} VND");

                step = StepMenu::Main;
                continue;
            }
        }
    }
}

#[derive(Debug)]
enum StepMenu {
    Main,
    Drink,
    TopUp,
}

#[derive(Debug)]
struct DrinkSlot {
    id: u8,
    name: String,
    price: u32,
    quantity: u32,
}

#[derive(Debug)]
struct VendingMachine {
    slots: [DrinkSlot; 3],
    balance: u32,
    revenue: u32,
}

#[derive(Debug)]
enum MachineError {
    Format(String),
    NotFound {
        id: u8,
    },
    OutOfStock {
        name: String,
    },
    NotEnoughMoney {
        drink_price: u32,
        remaining_balance: u32,
    },
}

impl DrinkSlot {
    fn new(id: u8, name: &str, price: u32, quantity: u32) -> Self {
        Self {
            id,
            name: String::from(name),
            price,
            quantity,
        }
    }

    fn describe(&self) -> String {
        let quantity = self.quantity;
        let status = if quantity > 0 {
            format!("Qty: {quantity}")
        } else {
            String::from("Out of stock")
        };
        format!("#{} {:<13} - {} VND ({status})", self.id, self.name, self.price)
    }

    fn is_in_stock(&self) -> bool {
        self.quantity > 0
    }

    fn sell(&mut self) -> Result<(), MachineError> {
        if self.quantity >= 1 {
            self.quantity -= 1;
            return Ok(());
        }
        let drink_name = self.name.clone();
        Err(MachineError::OutOfStock { name: drink_name })
    }
}

impl VendingMachine {
    fn new(slots: [DrinkSlot; 3]) -> Self {
        Self {
            slots,
            balance: 0,
            revenue: 0,
        }
    }

    fn view_menu(&self) {
        println!("\n\nLet's see what's left today, probably unsold:");
        for slot in &self.slots {
            println!("    {}", slot.describe());
        }
    }

    fn top_up(&mut self, amount: u32) -> Option<(u32, u32)> {
        match self.balance.checked_add(amount) {
            Some(new_balance) => {
                self.balance = new_balance;
                Some((amount, new_balance))
            }
            None => None,
        }
    }

    fn withdraw(&mut self) -> Option<u32> {
        let balance = self.balance;
        if balance > 0 {
            self.balance = 0;
            Some(balance)
        } else {
            None
        }
    }

    fn view_balance(&self) {
        println!("Current balance is {} VND", self.balance);
    }

    fn close(self) {
        println!("-> Total revenue: {}", self.revenue);
        println!("I'm going to bed, closed for business, byeeeeee");
    }

    fn buy_drink(&mut self, id: u8) -> Result<(&str, u32), MachineError> {
        let Some(drink) = self.slots.iter_mut().find(|x| x.id == id) else {
            return Err(MachineError::NotFound { id });
        };
        if !drink.is_in_stock() {
            let drink_name = drink.name.clone();
            return Err(MachineError::OutOfStock { name: drink_name });
        }
        if drink.price > self.balance {
            return Err(MachineError::NotEnoughMoney {
                drink_price: drink.price,
                remaining_balance: self.balance,
            });
        }

        drink.sell()?;
        self.balance = self.balance.saturating_sub(drink.price);
        self.revenue = self.revenue.saturating_add(drink.price);

        Ok((&drink.name, self.balance))
    }
}

fn read_line_trimmed(prompt: &str) -> Result<String, MachineError> {
    print!("{prompt}");
    let mut input: String = String::new();

    let Ok(_) = io::stdout().flush() else {
        return Err(MachineError::Format(String::from("An error occurred")));
    };

    match io::stdin().read_line(&mut input) {
        Ok(0) => return Err(MachineError::Format(String::from("Input error"))),
        Ok(_) => {}
        Err(_) => return Err(MachineError::Format(String::from("Failed to read input"))),
    }

    Ok(input.trim().to_string())
}
