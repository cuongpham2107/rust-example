// Chúng ta đang thu thập các loại trái cây khác nhau để nướng một chiếc bánh trái cây ngon.
// Để làm điều này, chúng ta có một cái giỏ, được biểu diễn dưới dạng bản đồ băm. Khóa
// đại diện cho tên của mỗi loại trái cây chúng ta thu thập và giá trị đại diện cho số
// lượng của loại trái cây đó chúng ta đã thu thập. Ba loại trái cây -
// Táo (4), Xoài (2) và Vải (5) đã có sẵn trong giỏ. Bạn
// phải thêm trái cây vào giỏ sao cho có ít nhất một quả mỗi loại và
// tổng số nhiều hơn 11 - chúng ta có nhiều miệng cần cho ăn. Bạn không được phép
// thêm bất kỳ loại trái cây nào đã có sẵn trong giỏ (Táo,
// Xoài và Vải).

use std::collections::HashMap;

#[derive(Hash, PartialEq, Eq, Debug)]
enum Fruit {
    Apple,
    Banana,
    Mango,
    Lychee,
    Pineapple,
}

fn fruit_basket(basket: &mut HashMap<Fruit, u32>) {
    let fruit_kinds = [
        Fruit::Apple,
        Fruit::Banana,
        Fruit::Mango,
        Fruit::Lychee,
        Fruit::Pineapple,
    ];

    for fruit in fruit_kinds {
        // TODO: Thêm các loại trái cây mới nếu chúng chưa có trong giỏ.
        // Lưu ý rằng bạn không được phép thêm bất kỳ loại trái cây nào
        // đã có sẵn!
        if !basket.contains_key(&fruit) {
            basket.insert(fruit, 1);
        }
    }
}

fn main() {
    // HashMap với Enum key: kiểu dữ liệu nào cũng làm key được miễn có Hash + Eq
    let mut basket = HashMap::new();
    basket.insert(Fruit::Apple, 4);
    basket.insert(Fruit::Mango, 2);
    basket.insert(Fruit::Lychee, 5);

    println!("=== Before adding missing fruits ===");
    for (fruit, count) in &basket {
        println!("  {:?}: {}", fruit, count);
    }

    // Thêm các loại trái cây còn thiếu
    fruit_basket(&mut basket);

    println!("\n=== After fruit_basket() ===");
    for (fruit, count) in &basket {
        println!("  {:?}: {}", fruit, count);
    }
    println!("Total: {} fruits of {} types", basket.values().sum::<u32>(), basket.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    // Đừng sửa hàm này!
    fn get_fruit_basket() -> HashMap<Fruit, u32> {
        let content = [(Fruit::Apple, 4), (Fruit::Mango, 2), (Fruit::Lychee, 5)];
        HashMap::from_iter(content)
    }

    #[test]
    fn test_given_fruits_are_not_modified() {
        let mut basket = get_fruit_basket();
        fruit_basket(&mut basket);
        assert_eq!(*basket.get(&Fruit::Apple).unwrap(), 4);
        assert_eq!(*basket.get(&Fruit::Mango).unwrap(), 2);
        assert_eq!(*basket.get(&Fruit::Lychee).unwrap(), 5);
    }

    #[test]
    fn at_least_five_types_of_fruits() {
        let mut basket = get_fruit_basket();
        fruit_basket(&mut basket);
        let count_fruit_kinds = basket.len();
        assert!(count_fruit_kinds >= 5);
    }

    #[test]
    fn greater_than_eleven_fruits() {
        let mut basket = get_fruit_basket();
        fruit_basket(&mut basket);
        let count = basket.values().sum::<u32>();
        assert!(count > 11);
    }

    #[test]
    fn all_fruit_types_in_basket() {
        let fruit_kinds = [
            Fruit::Apple,
            Fruit::Banana,
            Fruit::Mango,
            Fruit::Lychee,
            Fruit::Pineapple,
        ];

        let mut basket = get_fruit_basket();
        fruit_basket(&mut basket);

        for fruit_kind in fruit_kinds {
            let Some(amount) = basket.get(&fruit_kind) else {
                panic!("Fruit kind {fruit_kind:?} was not found in basket");
            };
            assert!(*amount > 0);
        }
    }
}
