use std::collections::HashMap;

pub fn run() {
    expense_management();
    text_analyzer();
}

// Initially, when writing Vec, I created an Enum for convenience.
// When reading the HashMap prompt and seeing Category had to be the key, I wondered: "Wait, can an enum be used as a key?"
// After looking it up, yes it can, but it must implement these Traits.
// The compiler also requires Clone and Copy so insert/entry in HashMap doesn't move the enum away.
#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
enum Category {
    FoodAndDrink,
    Transportation,
    Education,
}

#[derive(Debug)]
struct Expense {
    title: String,
    category: Category,
    amount: u32,
}

impl Category {
    fn describe(&self) -> &str {
        match self {
            Self::FoodAndDrink => "food and snacks",
            Self::Education => "learning stuff",
            Self::Transportation => "getting around",
        }
    }
}

impl Expense {
    fn describe(&self) -> String {
        format!(
            "Actually, this {} item was spent on {}, around {} VND",
            self.title,
            self.category.describe(),
            self.amount
        )
    }
}

fn expense_management() {
    let e1: Expense = Expense {
        title: String::from("Family meals"),
        category: Category::FoodAndDrink,
        amount: 500_000,
    };
    let e2: Expense = Expense {
        title: String::from("Back-scratching course"),
        category: Category::Education,
        amount: 2_000_000,
    };
    let e3: Expense = Expense {
        title: String::from("Bicycle gas money"),
        category: Category::Transportation,
        amount: 10_000_000,
    };
    let e4: Expense = Expense {
        title: String::from("Pate for the neighbor's cat"),
        category: Category::FoodAndDrink,
        amount: 20_000_000,
    };
    let e5: Expense = Expense {
        title: String::from("Lonely Youth Support Association fee"),
        category: Category::Education,
        amount: 2_000,
    };

    let mut expenses: Vec<Expense> = vec![e1, e2, e3, e4];

    // Wife asks if the neighbor's cat is male or female, checking how much was spent
    match expenses.get(3) {
        Some(expense) => println!("{}", expense.describe()),
        None => println!("No idea, it wasn't me, you have to trust me"),
    }

    // Surely he spent on something else, no way there are only 4 expenses
    match expenses.get(99) {
        Some(expense) => println!("{}", expense.describe()),
        None => println!("No idea, it wasn't me, you have to trust me"),
    }

    fn safe_remove(expenses: &mut Vec<Expense>, index: usize) -> Option<Expense> {
        // Initially I wrote `if let Some(_) = expenses.get(index)` but clippy suggested changing it to:
        if expenses.get(index).is_some() {
            return Some(expenses.remove(index));
        }
        None
    }

    // Better delete one before the wife starts asking questions
    match safe_remove(&mut expenses, 1) {
        Some(ex) => println!(
            "Awesome, deleted it! Why was {} {} VND anyway, better delete before wife gets suspicious",
            ex.title, ex.amount
        ),
        None => println!("Huh?"),
    }

    // Looks like I'm spending a bit too much, better tone it down
    for ex in &mut expenses {
        ex.amount = ex.amount.saturating_sub(500_000);
    }

    // Let's check again
    for ex in &expenses {
        println!("{}", ex.describe());
    }

    // What was the first expense again?
    let ex1 = &expenses[0];
    println!("{}", ex1.describe());

    expenses.push(e5);

    // Putting push before ex1's last use causes an error:
    // cannot borrow `expenses` as mutable because it is also borrowed as immutable
    // lesson_4_collections.rs(107, 16): immutable borrow occurs here
    // lesson_4_collections.rs(111, 20): immutable borrow later used here
    // mutable borrow occurs here
    // Fix => Move the print statement using ex1 above push

    // HASH MAP
    // fn total_amount_by_category(expenses: &Vec<Expense>) -> HashMap<Category, u32> {
    fn total_amount_by_category(expenses: &[Expense]) -> HashMap<Category, u32> {
        let mut totals: HashMap<Category, u32> = HashMap::new();

        for ex in expenses {
            // Also learned how to use .and_modify() instead of binding with let as you showed
            // totals.entry(ex.category).and_modify(|total| *total += ex.amount).or_insert(0);
            // But the line above misses the first entry's amount (reminded in another session)
            totals
                .entry(ex.category)
                .and_modify(|total| *total += ex.amount)
                .or_insert(ex.amount);
        }
        totals
    }

    // Extract totals for shared use
    let totals = total_amount_by_category(&expenses);

    // Oh, each element is a Tuple
    for (cate, total) in &totals {
        println!("Category {}, total: {} VND", cate.describe(), total);
    }

    //
    println!("\nMarker line so it's easier to read when opening the terminal :)))");
    let f_and_d = totals.get(&Category::FoodAndDrink).copied().unwrap_or(0);
    println!(
        "Spent on {}: {} VND",
        Category::FoodAndDrink.describe(),
        f_and_d
    );
}

fn text_analyzer() {
    let text = "rust is great but rust is also hard";

    let mut counter: HashMap<&str, u32> = HashMap::new();

    for t in text.split_whitespace() {
        counter
            .entry(t)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    println!("\n{:<10} Occurrences", "Word");
    for (text, count) in counter {
        println!("{:<10} {}", text, count);
    }
}
