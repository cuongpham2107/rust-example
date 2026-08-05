fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    #[test]
    fn slice_out_of_array() {
        let a = [1, 2, 3, 4, 5];

        // TODO: Lấy một slice tên `nice_slice` từ mảng `a` sao cho bài kiểm tra vượt qua.
        // let nice_slice = ???
        let nice_slice = &a[1..4];
        assert_eq!([2, 3, 4], nice_slice);
    }
}
