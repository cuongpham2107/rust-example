// Đây là một chương trình đang cố gắng sử dụng phiên bản hoàn chỉnh của
// hàm `total_cost` từ bài tập trước. Tuy nhiên nó không hoạt động!
// Tại sao vậy? Ta nên làm gì để sửa nó?

use std::num::ParseIntError;

// Đừng sửa hàm này.
fn total_cost(item_quantity: &str) -> Result<i32, ParseIntError> {
    let processing_fee = 1;
    let cost_per_item = 5;
    let qty = item_quantity.parse::<i32>()?;

    Ok(qty * cost_per_item + processing_fee)
}

// TODO: Sửa lỗi biên dịch bằng cách thay đổi chữ ký và phần thân của hàm `main`.
fn main() -> Result<(), ParseIntError> {
    let mut tokens = 100;
    let pretend_user_input = "8";

    // Đừng sửa dòng này.
    let cost = total_cost(pretend_user_input)?;

    if cost > tokens {
        println!("You can't afford that many!");
    } else {
        tokens -= cost;
        println!("You now have {tokens} tokens.");
    }
    Ok(())
}
