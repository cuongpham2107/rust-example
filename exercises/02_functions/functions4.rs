// Cửa hàng này đang có đợt giảm giá: nếu giá là số chẵn, bạn được giảm 10
// Rustbucks, nhưng nếu là số lẻ, bạn được giảm 3 Rustbucks.
// Đừng bận tâm về phần thân hàm, hiện tại chúng ta chỉ quan tâm đến
// chữ ký hàm.

fn is_even(num: i64) -> bool {
    num % 2 == 0
}

// TODO: Sửa chữ ký hàm.
fn sale_price(price: i64) -> i64 {
    if is_even(price) {
        price - 10
    } else {
        price - 3
    }
}

fn main() {
    let original_price = 51;
    println!("Your sale price is {}", sale_price(original_price));
}
