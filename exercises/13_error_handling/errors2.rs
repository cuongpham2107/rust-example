// Giả sử ta đang viết một trò chơi mà bạn có thể mua vật phẩm bằng token.
// Mỗi vật phẩm có giá 5 token, và mỗi lần mua sẽ có phí xử lý 1 token.
// Người chơi sẽ nhập số lượng vật phẩm họ muốn mua, và hàm `total_cost`
// sẽ tính tổng chi phí của các vật phẩm. Vì người chơi nhập số lượng,
// ta nhận được dưới dạng chuỗi. Họ có thể đã nhập bất cứ thứ gì,
// không chỉ là số!
//
// Hiện tại, hàm này hoàn toàn không xử lý trường hợp lỗi. Điều ta muốn
// làm là: Nếu ta gọi hàm `total_cost` với một chuỗi không phải là số,
// hàm đó sẽ trả về `ParseIntError`. Trong trường hợp đó, ta muốn
// trả về ngay lỗi đó từ hàm của ta và không cố nhân và cộng nữa.
//
// Có ít nhất hai cách để triển khai đều đúng. Nhưng một cách
// ngắn hơn rất nhiều!

use std::num::ParseIntError;

fn total_cost(item_quantity: &str) -> Result<i32, ParseIntError> {
    let processing_fee = 1;
    let cost_per_item = 5;

    // TODO: Xử lý trường hợp lỗi như đã mô tả ở trên.
    let qty = item_quantity.parse::<i32>();

    // Ok(qty * cost_per_item + processing_fee)
    match qty {
        Ok(qty) => Ok(qty * cost_per_item + processing_fee),
        Err(e) => Err(e),
    }
}

fn main() {
    let result = total_cost("beep boop");
    println!("{:?}", result);

    let result = total_cost("34");
    println!("{:?}", result);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::IntErrorKind;

    #[test]
    fn item_quantity_is_a_valid_number() {
        assert_eq!(total_cost("34"), Ok(171));
    }

    #[test]
    fn item_quantity_is_an_invalid_number() {
        assert_eq!(
            total_cost("beep boop").unwrap_err().kind(),
            &IntErrorKind::InvalidDigit,
        );
    }
}
