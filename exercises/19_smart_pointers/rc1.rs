// Trong bài tập này, chúng ta muốn thể hiện khái niệm nhiều chủ sở hữu thông qua
// kiểu `Rc<T>`. Đây là mô hình hệ mặt trời của chúng ta - có một kiểu `Sun` và
// nhiều `Planet`. Các hành tinh sở hữu mặt trời, thể hiện rằng chúng
// quay quanh mặt trời.

use std::rc::Rc;

#[derive(Debug)]
struct Sun;

#[derive(Debug)]
enum Planet {
    Mercury(Rc<Sun>),
    Venus(Rc<Sun>),
    Earth(Rc<Sun>),
    Mars(Rc<Sun>),
    Jupiter(Rc<Sun>),
    Saturn(Rc<Sun>),
    Uranus(Rc<Sun>),
    Neptune(Rc<Sun>),
}

impl Planet {
    fn details(&self) {
        println!("Hi from {self:?}!");
    }
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc1() {
        let sun = Rc::new(Sun);
        println!("reference count = {}", Rc::strong_count(&sun)); // 1 tham chiếu

        let mercury = Planet::Mercury(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 2 tham chiếu
        mercury.details();

        let venus = Planet::Venus(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 3 tham chiếu
        venus.details();

        let earth = Planet::Earth(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 4 tham chiếu
        earth.details();

        let mars = Planet::Mars(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 5 tham chiếu
        mars.details();

        let jupiter = Planet::Jupiter(Rc::clone(&sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 6 tham chiếu
        jupiter.details();

        // TODO
        let saturn = Planet::Saturn(Rc::new(Sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 7 tham chiếu
        saturn.details();

        // TODO
        let uranus = Planet::Uranus(Rc::new(Sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 8 tham chiếu
        uranus.details();

        // TODO
        let neptune = Planet::Neptune(Rc::new(Sun));
        println!("reference count = {}", Rc::strong_count(&sun)); // 9 tham chiếu
        neptune.details();

        assert_eq!(Rc::strong_count(&sun), 9);

        drop(neptune);
        println!("reference count = {}", Rc::strong_count(&sun)); // 8 tham chiếu

        drop(uranus);
        println!("reference count = {}", Rc::strong_count(&sun)); // 7 tham chiếu

        drop(saturn);
        println!("reference count = {}", Rc::strong_count(&sun)); // 6 tham chiếu

        drop(jupiter);
        println!("reference count = {}", Rc::strong_count(&sun)); // 5 tham chiếu

        drop(mars);
        println!("reference count = {}", Rc::strong_count(&sun)); // 4 tham chiếu

        // TODO
        println!("reference count = {}", Rc::strong_count(&sun)); // 3 tham chiếu

        // TODO
        println!("reference count = {}", Rc::strong_count(&sun)); // 2 tham chiếu

        // TODO
        println!("reference count = {}", Rc::strong_count(&sun)); // 1 tham chiếu

        assert_eq!(Rc::strong_count(&sun), 1);
    }
}
