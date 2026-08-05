// TODO: Sửa lỗi biên dịch về việc gọi một hàm private.
mod sausage_factory {
    // Đừng để ai bên ngoài module này nhìn thấy cái này!
    fn get_secret_recipe() -> String {
        String::from("Ginger")
    }

    pub fn make_sausage() {
        get_secret_recipe();
        println!("sausage!");
    }
}

fn main() {
    sausage_factory::make_sausage();
}
