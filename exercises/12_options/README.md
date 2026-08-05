# Options
Kiểu dữ liệu Option biểu thị một giá trị tùy chọn: mỗi Option hoặc là Some và chứa một giá trị, hoặc là None và không chứa giá trị nào.

Kiểu dữ liệu Option rất phổ biến trong mã Rust, vì chúng có một số công dụng:

- Giá trị khởi tạo
- Giá trị trả về cho các hàm không được định nghĩa trên toàn bộ phạm vi đầu vào của chúng (các hàm một phần)
- Giá trị trả về để báo cáo các lỗi đơn giản, trong đó None được trả về khi xảy ra lỗi
- Các trường cấu trúc tùy chọn
- Các trường cấu trúc có thể được cho mượn hoặc "lấy"
- Các đối số hàm tùy chọn
- Con trỏ có thể null
- Hoán đổi các phần tử trong các tình huống khó khăn
## Further Information

- [Option Enum Format](https://doc.rust-lang.org/book/ch10-01-syntax.html#in-enum-definitions)
- [Option Module Documentation](https://doc.rust-lang.org/std/option/)
- [Option Enum Documentation](https://doc.rust-lang.org/std/option/enum.Option.html)
- [if let](https://doc.rust-lang.org/rust-by-example/flow_control/if_let.html)
- [while let](https://doc.rust-lang.org/rust-by-example/flow_control/while_let.html)
