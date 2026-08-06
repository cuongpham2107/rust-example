// Công cụ Clippy là một tập hợp các lint để phân tích code của bạn nhằm
// phát hiện các lỗi phổ biến và cải thiện code Rust của bạn.
//
// Đối với các bài tập này, code sẽ không biên dịch được khi có cảnh báo
// Clippy. Hãy kiểm tra các gợi ý của Clippy từ đầu ra để giải bài tập.

fn main() {
    // TODO: Sửa lint Clippy ở dòng này.
    // let pi = 3.14;
    let pi = std::f32::consts::PI;
    let radius: f32 = 5.0;

    let area = pi * radius.powi(2);

    println!("The area of a circle with radius {radius:.2} is {area:.5}");
}
