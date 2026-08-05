// Hãy định nghĩa một mô hình đơn giản để theo dõi tiến độ bài tập Rustlings.
// Tiến độ sẽ được mô hình hóa bằng hash map. Tên bài tập là khóa và
// tiến độ là giá trị. Hai hàm đếm đã được tạo để đếm số lượng bài tập
// với một tiến độ nhất định. Hãy tạo lại chức năng đếm này bằng iterator.
// Cố gắng không dùng vòng lặp mệnh lệnh (for/while).

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Progress {
    None,
    Some,
    Complete,
}

fn count_for(map: &HashMap<String, Progress>, value: Progress) -> usize {
    let mut count = 0;
    for val in map.values() {
        if *val == value {
            count += 1;
        }
    }
    count
}

// TODO: Triển khai chức năng của `count_for` nhưng bằng iterator thay vì
// vòng lặp `for`.
// Đếm số bài tập có trạng thái `value` trong MỘT hash map.
// Chuỗi xử lý:
//   map.values()              → iterator duyệt qua các giá trị Progress (bỏ qua key)
//   .filter(|&val| *val == value) → giữ lại những giá trị khớp với `value`
//                                   `&val` destructure tham chiếu &&Progress → &Progress
//                                   `*val` dereference để so sánh với `value` (Progress)
//   .count()                  → đếm số phần tử còn lại sau filter
fn count_iterator(map: &HashMap<String, Progress>, value: Progress) -> usize {
    // `map` is a hash map with `String` keys and `Progress` values.
    // map = { "variables1": Complete, "from_str": None, … }
    //
    map.values().filter(|&val| *val == value).count()
}

fn count_collection_for(collection: &[HashMap<String, Progress>], value: Progress) -> usize {
    let mut count = 0;
    for map in collection {
        for val in map.values() {
            if *val == value {
                count += 1;
            }
        }
    }
    count
}

// TODO: Triển khai chức năng của `count_collection_for` nhưng bằng
// iterator thay vì vòng lặp `for`.
// Đếm số bài tập có trạng thái `value` trên MỘT TẬP HỢP các hash map (slice).
// Chuỗi xử lý:
//   collection.iter()         → iterator duyệt từng hash map trong slice
//   .flat_map(|map| map.values()) → với mỗi map, lấy iterator values của nó,
//                                   rồi "là phẳng" tất cả thành MỘT iterator duy nhất
//                                   (thay vì iterator của iterator)
//   .filter(|&val| *val == value) → giữ lại Progress khớp với `value`
//   .count()                  → đếm tổng số
fn count_collection_iterator(collection: &[HashMap<String, Progress>], value: Progress) -> usize {
    // `collection` is a slice of hash maps.
    // collection = [{ "variables1": Complete, "from_str": None, … },
    //               { "variables2": Complete, … }, … ]
    //
    collection
        .iter()
        .flat_map(|map| map.values())
        .filter(|&val| *val == value)
        .count()
}

fn main() {
    // Bạn có thể thử nghiệm tại đây nếu muốn.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_map() -> HashMap<String, Progress> {
        use Progress::*;

        let mut map = HashMap::new();
        map.insert(String::from("variables1"), Complete);
        map.insert(String::from("functions1"), Complete);
        map.insert(String::from("hashmap1"), Complete);
        map.insert(String::from("arc1"), Some);
        map.insert(String::from("as_ref_mut"), None);
        map.insert(String::from("from_str"), None);

        map
    }

    fn get_vec_map() -> Vec<HashMap<String, Progress>> {
        use Progress::*;

        let map = get_map();

        let mut other = HashMap::new();
        other.insert(String::from("variables2"), Complete);
        other.insert(String::from("functions2"), Complete);
        other.insert(String::from("if1"), Complete);
        other.insert(String::from("from_into"), None);
        other.insert(String::from("try_from_into"), None);

        vec![map, other]
    }

    #[test]
    fn count_complete() {
        let map = get_map();
        assert_eq!(count_iterator(&map, Progress::Complete), 3);
    }

    #[test]
    fn count_some() {
        let map = get_map();
        assert_eq!(count_iterator(&map, Progress::Some), 1);
    }

    #[test]
    fn count_none() {
        let map = get_map();
        assert_eq!(count_iterator(&map, Progress::None), 2);
    }

    #[test]
    fn count_complete_equals_for() {
        let map = get_map();
        let progress_states = [Progress::Complete, Progress::Some, Progress::None];
        for progress_state in progress_states {
            assert_eq!(
                count_for(&map, progress_state),
                count_iterator(&map, progress_state),
            );
        }
    }

    #[test]
    fn count_collection_complete() {
        let collection = get_vec_map();
        assert_eq!(
            count_collection_iterator(&collection, Progress::Complete),
            6,
        );
    }

    #[test]
    fn count_collection_some() {
        let collection = get_vec_map();
        assert_eq!(count_collection_iterator(&collection, Progress::Some), 1);
    }

    #[test]
    fn count_collection_none() {
        let collection = get_vec_map();
        assert_eq!(count_collection_iterator(&collection, Progress::None), 4);
    }

    #[test]
    fn count_collection_equals_for() {
        let collection = get_vec_map();
        let progress_states = [Progress::Complete, Progress::Some, Progress::None];

        for progress_state in progress_states {
            assert_eq!(
                count_collection_for(&collection, progress_state),
                count_collection_iterator(&collection, progress_state),
            );
        }
    }
}
