use std::fmt::Display;

pub fn run() {
    let p1 = Product {
        name: "Superhero figure".to_string(),
        price: 500_000,
    };
    let p2 = Product {
        name: "Princess figure".to_string(),
        price: u32::MAX,
    };
    let p3 = Product {
        name: "Buddy figure".to_string(),
        price: 0,
    };

    let e1 = Employee {
        name: "Luong Duc Trong".to_string(),
        department: "Eat and Sleep department".to_string(),
    };

    println!("------------------");
    println!("{p1}");
    println!("{e1}");

    println!("------------------");
    let ps = vec![p1, p2, p3]; // p1, p2, p3 moved here

    let best_models = filter_by(&ps, |model| model.price > 100_000);

    for model in &best_models {
        println!("{model}");
    }

    println!("------------------");
    print_all(&ps);

    println!("------------------");
    let page = Page {
        items: ps, // ps moved here
        page_index: 0,
    };

    page.display_page();
}

trait Describable {
    fn sumarize(&self) -> String;
}

#[derive(Debug, Clone, PartialEq)]
struct Product {
    name: String,
    price: u32,
}

#[derive(Debug)]
struct Employee {
    name: String,
    department: String,
}

struct Page<T> {
    items: Vec<T>,
    page_index: usize,
}

impl Describable for Product {
    fn sumarize(&self) -> String {
        format!("Product: {} ({} VND)", self.name, self.price)
    }
}

impl Describable for Employee {
    fn sumarize(&self) -> String {
        format!("Employee: {} ({})", self.name, self.department)
    }
}

impl Display for Product {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.sumarize())
    }
}

impl Display for Employee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.sumarize())
    }
}

impl<T: Display> Page<T> {
    fn format_page(&self) -> String {
        let header_str = format!("--- Page {} ---\n", self.page_index + 1);

        let items_str = self
            .items
            .iter()
            .map(|item| item.to_string())
            .collect::<Vec<_>>()
            .join("\n");

        format!("{header_str}{items_str}")
    }

    // You taught me to separate data formatting from side-effects for easier testing
    fn display_page(&self) {
        println!("{}", self.format_page());
    }
}

fn print_all<T: Display>(inputs: &[T]) {
    inputs
        .iter()
        // Figured this one out myself
        .enumerate()
        .for_each(|(i, x)| println!("{}. {x}", i + 1));
}

fn filter_by<T: Clone, F>(inputs: &[T], filter_fn: F) -> Vec<T>
where
    F: Fn(&T) -> bool, // needed help on this part since I didn't know the Fn(&T) -> bool syntax
{
    inputs
        .iter()
        .filter(|i| filter_fn(i))
        // Use cloned to convert &T -> T
        .cloned()
        .collect::<Vec<_>>()
    // verdict: kinda trippy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_by() {
        let p1 = Product {
            name: "Superhero figure".to_string(),
            price: 500_000,
        };
        let p2 = Product {
            name: "Princess figure".to_string(),
            price: u32::MAX,
        };
        let p3 = Product {
            name: "Buddy figure".to_string(),
            price: 0,
        };

        let ps = vec![p1.clone(), p2.clone(), p3.clone()];
        let results = filter_by(&ps, |model| model.price > 100_000);

        assert_eq!(results.len(), 2);
        // You (in another session) just showed me how to compare Vecs
        assert_eq!(results, vec![p1.clone(), p2.clone()]);
    }

    #[test]
    fn test_page() {
        let p1 = Product {
            name: "Superhero figure".to_string(),
            price: 500_000,
        };
        let p2 = Product {
            name: "Princess figure".to_string(),
            price: u32::MAX,
        };

        let ps_page = Page {
            page_index: 0,
            items: vec![p1, p2],
        };

        let e1 = Employee {
            name: "Luong Duc Trong".to_string(),
            department: "Department of Eating and Sleeping".to_string(),
        };
        let e2 = Employee {
            name: "Trong Luong Duc".to_string(),
            department: "Department of Sleeping and Eating".to_string(),
        };

        let es_page = Page {
            page_index: 1,
            items: vec![e1, e2],
        };

        assert!(ps_page.format_page().contains("--- Page 1 ---"));
        assert!(
            es_page
                .format_page()
                .contains("Employee: Luong Duc Trong (Department of Eating and Sleeping)")
        );
    }
}
