fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    // TODO: Sửa lỗi biên dịch chỉ bằng cách sắp xếp lại các dòng trong bài kiểm tra.
    // Đừng thêm, sửa hoặc xóa bất kỳ dòng nào.
    #[test]
    fn move_semantics4() {
        let mut x = Vec::new();
        let y = &mut x;
        y.push(42);
        let z = &mut x;
        z.push(13);
        assert_eq!(x, [42, 13]);
    }
}
