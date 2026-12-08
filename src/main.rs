use eco_healthcare_workload_scheduler::{Item, select};

fn main() {
    let items = [
        Item {
            id: "primary".into(),
            priority: 5,
            active: true,
        },
        Item {
            id: "secondary".into(),
            priority: 2,
            active: true,
        },
    ];
    match select(&items, 1) {
        Ok(selection) => println!("Clinical care operations: {:?}", selection.selected),
        Err(error) => {
            eprintln!("selection failed: {error:?}");
            std::process::exit(1);
        }
    }
}
