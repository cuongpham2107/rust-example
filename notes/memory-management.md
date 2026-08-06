# Tổng hợp về quản lý bộ nhớ trong Rust

## Stack vs Heap

| | Stack | Heap |
|---|---|---|
| **Tốc độ** | Cực nhanh (push/pop pointer) | Chậm hơn (tìm chỗ trống, cấp phát) |
| **Kích thước** | Cố định, biết tại compile time | Động, quyết định lúc runtime |
| **Quản lý** | Tự động theo scope (LIFO) | Manual hoặc qua smart pointer |
| **Dùng cho** | i32, bool, struct nhỏ, enum nhỏ | Vec, String, Box, dữ liệu lớn/động |

## Hệ thống Smart Pointers

| Smart Pointer | Heap? | Owner | Thread | Clone cost | Điển hình |
|---|---|---|---|---|---|
| `Box<T>` | Có | 1 | Có | Không clone được | Tree, trait object, dữ liệu lớn |
| `Rc<T>` | Có | Nhiều | Không | Chỉ tăng counter | Graph, share trong 1 thread |
| `Arc<T>` | Có | Nhiều | Có | Tăng atomic counter | Share giữa thread |
| `Cow<T>` | Tùy | 1 | Có | Clone lười chỉ khi ghi | String xử lý có điều kiện |
| `&T` | Không | 0 (mượn) | Có | 0 | Hàm chỉ đọc |
| `&mut T` | Không | 0 (mượn) | Không | 0 | Hàm cần sửa |
| `T` (stack) | Không | 1 | Có | Copy/Clone | Biến thường |

## Quy tắc chọn Smart Pointer

```
Cần share giữa nhiều thread?
  ├── YES → Arc<T>  (muốn ghi? Arc<Mutex<T>>)
  └── NO  → Cần share giữa nhiều owner trong 1 thread?
             ├── YES → Rc<T>  (muốn ghi? Rc<RefCell<T>>)
             └── NO  → Có đệ quy hoặc dữ liệu quá lớn?
                        ├── YES → Box<T>
                        └── NO  → Cần đôi khi clone, đôi khi mượn?
                                   ├── YES → Cow<T>
                                   └── NO  → stack thường là đủ
```

## Mở rộng (chưa có trong rustlings)

| Khái niệm | Vai trò | Thread? |
|---|---|---|
| `RefCell<T>` | Ghi qua &, check runtime | Không |
| `Cell<T>` | Ghi Copy types qua & | Không |
| `Mutex<T>` | Ghi an toàn multi-thread | Có |
| `RwLock<T>` | Nhiều reader, 1 writer | Có |
| `Pin<T>` | Chống move, cho async | Có |

## Combo thường gặp

```
Rc<RefCell<T>>    → nhiều owner cùng ghi được (single-thread)
Arc<Mutex<T>>     → nhiều owner cùng ghi được (multi-thread)
Arc<RwLock<T>>    → nhiều reader đồng thời, ghi độc quyền
Box<dyn Trait>    → trait object trên heap
Pin<Box<T>>       → dữ liệu không bao giờ bị move (async)
```
