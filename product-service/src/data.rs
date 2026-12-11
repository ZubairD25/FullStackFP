use crate::model::Product;
use crate::configuration::Settings;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Samsung 27-inch Monitor".to_string(),
            price: 249.99,
            description: "Full HD monitor for work and gaming.".to_string(),
            image: "/monitor.jpg".to_string()
        },
        Product {
            id: 2,
            name: "Logitech Wireless Mouse".to_string(),
            price: 39.99,
            description: "Comfortable wireless mouse for everyday use.".to_string(),
            image: "/mouse.jpg".to_string()
        },
        Product {
            id: 3,
            name: "Sony Wireless Headphones".to_string(),
            price: 199.99,
            description: "Wireless headphones with noise cancellation.".to_string(),
            image: "/headphones.jpg".to_string()
        },
        Product {
            id: 4,
            name: "Lenovo IdeaPad Laptop".to_string(),
            price: 799.99,
            description: "Laptop for productivity, studying and entertainment.".to_string(),
            image: "/laptop.jpg".to_string()
        },
        Product {
            id: 5,
            name: "PlayStation 5".to_string(),
            price: 649.99,
            description: "Next-generation gaming console.".to_string(),
            image: "/ps5.jpg".to_string()
        }
    ]
}