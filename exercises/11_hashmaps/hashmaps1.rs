// Cần định nghĩa một giỏ trái cây dưới dạng bản đồ băm. Khóa
// đại diện cho tên của loại trái cây và giá trị đại diện cho số lượng của loại trái cây đó
// cụ thể có trong giỏ. Bạn phải đặt ít nhất 3 loại trái cây khác nhau
// (ví dụ: táo, chuối, xoài) vào giỏ và tổng số lượng
// của tất cả các loại trái cây phải ít nhất là 5.

use std::collections::HashMap;

fn fruit_basket() -> HashMap<String, u32> {
    // TODO: Khai báo bản đồ băm.
    // let mut basket =
    let mut basket = HashMap::new();

    // Hai quả chuối đã được cho sẵn :)
    basket.insert(String::from("banana"), 2);

    // TODO: Thêm nhiều trái cây vào giỏ.
    basket.insert(String::from("apple"), 1);
    basket.insert(String::from("orange"), 3);

    basket
}

fn main() {
    // HashMap<K,V>: key-value map. insert thêm, get lấy giá trị
    let mut basket = HashMap::new();
    basket.insert(String::from("banana"), 2);
    basket.insert(String::from("apple"), 3);
    basket.insert(String::from("mango"), 1);

    println!("=== Fruit Basket ===");
    for (fruit, count) in &basket {
        println!("  {}: {}", fruit, count);
    }
    println!("Total fruits: {}", basket.values().sum::<u32>());
    println!("Has banana? {}", basket.contains_key("banana"));
    println!("Apple count: {:?}", basket.get("apple")); // Some(&3)

    // Lấy giá trị rồi sửa
    if let Some(count) = basket.get_mut("apple") {
        *count += 2; // thêm 2 quả táo
    }
    println!("After adding 2 apples: {:?}", basket.get("apple")); // Some(&5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_least_three_types_of_fruits() {
        let basket = fruit_basket();
        assert!(basket.len() >= 3);
    }

    #[test]
    fn at_least_five_fruits() {
        let basket = fruit_basket();
        assert!(basket.values().sum::<u32>() >= 5);
    }
}
