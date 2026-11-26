### Bài 0: Làm chủ Cargo & quy trình code Rust hàng ngày

> **Ngôn ngữ:** [English](./note.md) | Tiếng Việt

1. **`cargo check`** — _Kiểm tra code nhanh nhất (dùng liên tục lúc đang viết)_
2. **`cargo run`** (và `cargo build`) — _Biên dịch và chạy_
   - `cargo build`: dịch code thành file thực thi `target\debug\hello-world.exe` (chế độ dev, dịch nhanh để debug). Khi cần bản tối ưu tốc độ để phát hành thì dùng `cargo build --release` (nằm trong `target\release\`).
   - `cargo run`: tự động build nếu code có sửa rồi chạy luôn file `.exe` đó.

3. **`cargo fmt`** — _Tự động làm đẹp code theo chuẩn Rust_
   - `cargo fmt`: tự căn thụt đầu dòng, khoảng trắng, sắp xếp `use` trực tiếp vào file.
   - `cargo fmt --check`: chỉ kiểm tra xem file có đúng chuẩn format chưa (không sửa file).

4. **`cargo clippy`** — _Trợ lý bắt "code mùi" & gợi ý viết chuẩn Rust_

5. **`cargo test`** & **`cargo add`** _(sẽ dùng ở các chặng sau)_
   - `cargo test`: chạy các bài test tự động trong project.
   - `cargo add <tên_crate>`: cài thêm thư viện ngoài vào [`Cargo.toml`](./Cargo.toml) (không cần mở file gõ tay).

**Nhịp làm việc chuẩn khi mở VS Code:**
Gõ code (nhìn gợi ý/báo đỏ từ `rust-analyzer`) → Lưu (`Ctrl + S` tự `fmt`) → `cargo clippy` / `cargo check` → `cargo run` để kiểm chứng kết quả.

---

### Bài 1: Biến, Kiểu dữ liệu & Hàm (Đối chiếu TS / Java / C)

#### 1. Biến: `let`, `let mut`, `const` và Shadowing

- **`let` mặc định bất biến (immutable):** giống `const` trong JS/TS hoặc `final` biến cục bộ trong Java. Muốn sửa giá trị phải khai báo **`let mut`**.
- **`const` trong Rust:** hằng số _compile-time_ (giống `static final` hằng số trong Java), **bắt buộc** ghi rõ kiểu và viết HOA (`const MAX_RETRY: u32 = 3;`).
- **Shadowing:** khai báo lại `let x = ...` cùng tên trong cùng scope là hợp lệ, thậm chí **đổi được kiểu dữ liệu** (ví dụ `let input = "42"; let input: i32 = 42;`), khác với JS/TS/Java báo lỗi trùng tên biến.

#### 2. Kiểu dữ liệu cơ bản (Scalar & Compound)

- **Số nguyên:** `i8..i128` (có dấu), `u8..u128` (không dấu). Mặc định là `i32`. Riêng `usize` / `isize` theo kích thước con trỏ hệ thống (32/64-bit, dùng làm index mảng như `size_t` trong C).
- **Số thực:** `f64` (mặc định, như `number` JS / `double` Java) và `f32`.
- **Khác:** `bool` (`true`/`false`), `char` (4 bytes Unicode, dùng dấu nháy đơn `'🦀'`), chuỗi dùng nháy kép.
- **Tuple:** `(i32, f64, bool)` — giống tuple trong TS, truy cập `tup.0` hoặc destructuring `let (a, b, c) = tup;`.
- **Array:** `[i32; 3]` — độ dài **cố định lúc compile** (như mảng tĩnh trong C). Mảng co giãn giống `Array` JS / `ArrayList` Java là `Vec<T>` (học sau).

#### 3. Hàm & Tư duy Expression

- Tham số và giá trị trả về **bắt buộc** ghi rõ kiểu: `fn add(a: i32, b: i32) -> i32`.
- **Statement vs Expression:**
  - Dòng có `;` là _statement_ (thực hiện hành động, không trả về giá trị).
  - Dòng cuối trong `{ ... }` **không có `;`** là _expression_ — tự động là giá trị trả về (giống arrow function `=> a + b` trong JS). Nếu thêm `;` vào cuối, hàm trả về `()` (_unit type_, tương đương `void`).
- **Block `{ ... }`:** Là một _expression_ tạo scope cục bộ và trả về dòng cuối không có `;` (không phải anonymous function/closure; closure thật trong Rust dùng `|x| x + 1`, tương đương `(x) => x + 1` ở JS).
- **Lưu ý số thực & format:** `f64` dùng chuẩn IEEE 754 nên có sai số nhị phân giống JS (ví dụ `37.0 * 1.8 + 32.0 = 98.60000000000001`). Khi in dùng `println!("{fahrenheit:.1}");` để hiển thị 1 chữ số thập phân.

#### 4. Điều khiển luồng (`if/else`, `loop`, `while`, `for`)

- **Không có toán tử 3 ngôi `? :`** — dùng thẳng `if/else` như một expression: `let status = if temp > 37.5 { "Sốt" } else { "Bình thường" };`.
- Điều kiện sau `if` / `while` **bắt buộc phải là `bool`** (không có truthy/falsy như JS hay `0`/`1` như C), và **không cần ngoặc tròn** `(...)`.
- **3 kiểu vòng lặp:**
  - `loop { ... }`: lặp vô tận (thay `while (true)`), có thể `break value;` để trả về giá trị.
  - `while cond { ... }`: lặp theo điều kiện.
  - `for i in 1..=5 { ... }`: lặp theo range (`1..5` là 1→4, `1..=5` là 1→5) hoặc duyệt phần tử. Rust **không có** `for (i = 0; i < n; i++)` kiểu C.

- Tư duy "mọi thứ đều là expression"

  `let label = if x > 0 { "dương" } else { "không dương" };`

#### 5. Tách file thành module cơ bản (`mod` & `pub`)

- Trong [`src/main.rs`](./src/main.rs), khai báo `mod lesson_1;` để báo compiler nạp file [`src/lesson_1.rs`](./src/lesson_1.rs) (khác JS/TS là `import` tự kéo file, trong Rust phải có `mod` mới nạp file).
- Hàm trong module mặc định là **private**; muốn file ngoài gọi được phải thêm `pub fn ...`. Gọi qua `lesson_1::run();` hoặc `use lesson_1::run;` rồi `run();`.

#### 6. Đọc input bàn phím (`std::io`) & chuyển chuỗi sang số (`parse`)

- Đọc 1 dòng từ terminal: tạo `let mut input = String::new();` rồi gọi `std::io::stdin().read_line(&mut input)` (`read_line` nối thêm cả `\r\n` vào cuối nên cần `.trim()`).
- Dùng `print!("...")` không tự xuống dòng cần gọi `io::stdout().flush().unwrap();` để đẩy chữ ra màn hình trước khi dừng chờ nhập.
- Ép kiểu chuỗi → số an toàn với `parse()` (trả về `Result` thay vì `NaN` như JS):
  ```rust
  let guess: u32 = match input.trim().parse() {
      Ok(num) => num,
      Err(_) => continue,
  };
  ```

---

### Bài 2: Ownership, Borrowing & Slices ("Trái tim của Rust")

#### 1. Tại sao có Ownership? (So với C & JS/Java)

- **C:** tự `malloc`/`free` → nhanh nhưng dễ _double free_ hoặc _use-after-free_.
- **JS/Java:** dùng Garbage Collector (GC) → an toàn nhưng tốn RAM/GC pause, nhiều biến cùng trỏ và sửa chung 1 object.
- **Rust:** **không dùng GC, không `free` tay** — compiler theo dõi chủ sở hữu (Owner) lúc compile và tự chèn `drop()` đúng lúc Owner ra khỏi scope `}`.
- **3 quy tắc vàng:** (1) Mỗi giá trị có đúng 1 Owner; (2) Cùng lúc chỉ có 1 Owner; (3) Owner hết scope → giá trị tự bị `drop()`.

#### 2. `Copy` (Stack) vs `Move` (Heap) & `Clone`

- **Kiểu `Copy`** (nằm gọn trên Stack: `i32`, `f64`, `bool`, `char`, tuple toàn kiểu `Copy`): `let y = x;` sẽ sao chép giá trị, cả `x` và `y` đều dùng bình thường.
- **Kiểu sở hữu Heap** (như `String`, `Vec<T>`):
  - `let s2 = s1;` **KHÔNG** tạo 2 tham chiếu trỏ chung như JS/Java, mà là **Move** (chuyển quyền sở hữu sang `s2`, vô hiệu hóa `s1` ngay lúc compile để tránh _double free_).
  - Truyền `String` (không phải `&`) vào hàm cũng làm **Move** quyền sở hữu vào hàm đó; kết thúc hàm biến bị `drop()`.
  - Muốn nhân bản thật trên Heap (deep copy) phải gọi tường minh `.clone()`: `let s2 = s1.clone();`.

#### 3. References & Borrowing (`&T` vs `&mut T`)

- **Reference (`&`)** là tham chiếu an toàn (không bao giờ `null`, không bao giờ trỏ vào vùng đã `drop`), giúp hàm **mượn** dữ liệu mà không lấy mất Ownership.
- **Quy tắc Borrow Checker (chống Data Race lúc compile):**
  - **`&T` (Shared / Immutable Reference):** Mượn để đọc — **nhiều nơi** có thể cùng giữ `&T` một lúc, không được sửa.
  - **`&mut T` (Exclusive / Mutable Reference):** Mượn để sửa — tại 1 thời điểm chỉ được tồn tại **duy nhất 1 `&mut T`**, và không ai khác được giữ cả `&T` lẫn `&mut T` cùng lúc.
- **Non-Lexical Lifetimes (NLL):** Một lần mượn kết thúc ngay tại **dòng cuối cùng mà biến tham chiếu đó còn được sử dụng** (chứ không cần đợi tới dấu `}` cuối block).
- Khi sửa giá trị nguyên thủy qua `&mut`, dùng toán tử giải tham chiếu `*` (ví dụ `*n += 1;`); khi gọi method (như `s.push_str("!")`), Rust tự động dereference.

#### 4. Slices (`&str` và `&[T]`)

- **Slice** là tham chiếu tới một **phần liên tiếp** của dữ liệu (chỉ gồm con trỏ + độ dài `len`, không sở hữu Heap).
- **`&str` vs `&String`:**
  - `String`: sở hữu chuỗi trên Heap, co giãn được (`push`, `push_str`, `clear`).
  - `&str`: lát cắt chuỗi chỉ đọc (_string slice_). Luôn ưu tiên nhận `s: &str` cho tham số hàm chỉ đọc vì nó nhận được cả `&String` (nhờ _Deref coercion_), string literal `"abc"`, lẫn đoạn cắt `&s[0..3]`.
  - Chỉ dùng `&mut String` khi hàm cần thay đổi độ dài/nội dung chuỗi gốc, và trả về `String` khi hàm tạo chuỗi mới.
- **Tương tự với mảng/Vec:** dùng `&[T]` (ví dụ `nums: &[i32]`) thay vì `&Vec<i32>` để nhận được cả array `[i32; N]`, `Vec<i32>`, lẫn lát cắt `&arr[1..3]`.
- **Lưu ý UTF-8:** Cắt chuỗi `&s[start..end]` là cắt theo **byte**, nếu cắt giữa chừng một ký tự tiếng Việt/emoji sẽ bị panic! Nên dùng `char_indices()` hoặc `.find(...)` để lấy vị trí byte an toàn.
- **Expression cuối hàm vs `return` sớm:** Chỉ dùng expression (không `return`, không `;`) ở dòng cuối cùng trả về kết quả của khối/hàm; khi thoát sớm giữa vòng `for` / `loop` (early return), **bắt buộc dùng `return ...;`**.
- **Hiểu thông báo lỗi `clear()` + slice:** `word` mượn `&sentence` kéo dài tới dòng `println!("{word}")` cuối cùng; nên khi `sentence.clear()` xen vào giữa đòi `&mut sentence`, Borrow Checker báo lỗi **ngay tại dòng `clear()`** vì chính thao tác đòi quyền sửa đó xung đột với lượt mượn đọc đang còn sống.

---

### Bài 3: Struct, Enum, Option/Result & Pattern Matching

#### 1. `struct` & `impl` (Tách dữ liệu khỏi hành vi)

- Rust **không có `class` và không có kế thừa `extends`**: `struct` chỉ khai báo trường dữ liệu (fields), còn `impl TenStruct { ... }` chứa hàm/method gắn với struct đó.
- **`#[derive(Debug)]`:** gắn trên `struct` để in nhanh khi debug bằng `{:?}` hoặc `{:#?}` (pretty-print).
- **3 kiểu viết tắt quen thuộc:**
  - Field init shorthand: `Task { title, done: false }` (giống `{ title }` trong JS).
  - Struct update: `Task { done: true, ..task }` (giống `{ ...task, done: true }` — **cẩn thận:** các trường không phải `Copy` như `String` sẽ bị **Move** sang struct mới!).
  - Nên dùng `String` (thay vì `&str`) trong `struct` để struct tự sở hữu dữ liệu, tránh phải khai báo lifetime phức tạp.
- **Hàm & Method trong `impl`:**
  - **Associated function** (không có `self`): giống `static` method/factory trong Java, gọi qua `::` (ví dụ `Task::new(...)` trả về `Self`).
  - **Method** (có `self` ở tham số đầu, gọi qua `.`):
    - `&self`: mượn đọc (phổ biến nhất).
    - `&mut self`: mượn sửa (biến gốc phải là `let mut`).
    - `self`: **Move** luôn quyền sở hữu vào method (gọi xong biến cũ biến mất).
- **Partial Move trong `struct`:** Rust theo dõi Ownership tới **từng field riêng lẻ**. Khi dùng `..u1`, các field là `Copy` (như `u8`) vẫn dùng lại được ở `u1`, còn field không `Copy` (như `String`) bị Move sang `u2` làm `u1` rơi vào trạng thái _partially moved_ (không dùng lại được cả `u1` hay field đã Move).
- **Các dạng `struct` khác:** Tuple struct `struct Color(u8, u8, u8);` (đặt tên riêng cho bộ giá trị để tránh truyền nhầm) và Unit-like struct `struct Marker;` (0 bytes).

#### 2. `enum` mang dữ liệu & Pattern Matching (`match`, `if let`, `let ... else`)

- **`enum` trong Rust ≈ Discriminated Union của TypeScript** (tích hợp sẵn, không cần field `type` thủ công). Một `enum` có thể chứa hỗn hợp 3 loại variant:
  - Unit variant: `Quit`
  - Tuple variant: `Write(String)`, `ChangeColor(u8, u8, u8)`
  - Struct variant: `Move { x: i32, y: i32 }`
- `enum` cũng viết được `impl TenEnum { ... }` với `&self`, `&mut self`, `self` giống hệt `struct`.
- **`match` (nâng cấp vượt bậc của `switch`):**
  - **Không fall-through** (không cần `break`), **bắt buộc bao phủ hết 100% variant** (Exhaustive — thiếu nhánh là lỗi compile), và **là một expression** trả về giá trị.
  - **Nhánh mặc định:** dùng `other => ...` (có lấy giá trị) hoặc `_ => ...` (bỏ qua, không Move giá trị). Có thể gộp nhánh `1 | 2 => ...`, range `1..=5 => ...`, hoặc kèm điều kiện `if` (_match guard_).
  - **Bẫy Ownership khi `match`:** `match msg` sẽ Move field bên trong ra ngoài; muốn chỉ đọc phải `match &msg` (biến bóc ra tự thành `&...` nhờ _Match Ergonomics_), muốn sửa dùng `match &mut msg`.
- **`if let`:** Dùng khi chỉ quan tâm đúng 1 khuôn (thay cho `match` kèm `_ => ()`). Cú pháp: `if let Pattern = value { ... }` (khuôn bên trái, giá trị bên phải).
- **`let ... else`:** Thoát sớm cực gọn — nếu khớp thì mở biến ra dùng ngay ở scope ngoài, không khớp thì nhánh `else` bắt buộc `return` / `break` / `continue` / `panic!`.
- **Vì sao bóc `&TaskStatus` lại ra `&String` (chứ không phải `&str`)?** Vì variant `Blocked(String)` chứa `String` bên trong nên khi mượn nguyên enum (`&TaskStatus`), giá trị bóc ra giữ nguyên gốc là `&String` (chỉ khi truyền `&String` vào hàm nhận `&str` mới tự chuyển sang `&str`).
- **Đổi sang variant khác trong method `&mut self`:** dùng `*self = Self::VariantMoi { ... };` (giải tham chiếu `self` để ghi đè nguyên giá trị enum). Tương tự, khi sửa field số bên trong nhánh `match &mut self` cũng dùng `*field = ...;`.

#### 3. `Option<T>` — Thay thế hoàn toàn `null` / `undefined`

- Rust **không có `null` hay `undefined`**. Mọi giá trị có thể vắng mặt được gói trong `enum Option<T> { Some(T), None }` (đã nạp sẵn, gõ thẳng `Some(...)` và `None`).
- `Option<T>` và `T` là **hai kiểu khác nhau** → compiler ép bạn phải mở hộp kiểm tra `None` trước khi xài giá trị, dứt điểm hoàn toàn lỗi `NullPointerException` / `Cannot read properties of undefined`.
- **Các cách xử lý `Option<T>` hay dùng nhất:**
  - `match opt { Some(v) => ..., None => ... }`: xử lý đủ 2 nhánh.
  - `if let Some(v) = opt { ... }` hoặc `let Some(v) = opt else { return; };`: chỉ quan tâm khi có giá trị hoặc thoát sớm.
  - `.unwrap_or(default)` / `.unwrap_or_else(|| ...)`: lấy giá trị dự phòng nếu là `None` (tương đương toán tử `??` trong JS/TS).
  - `.as_ref()`: chuyển `Option<String>` → `Option<&String>` để mượn đọc mà không Move dữ liệu bên trong.
  - `.unwrap()` / `.expect("msg")`: ép mở hộp, gặp `None` sẽ **panic** (chỉ dùng trong test/ví dụ hoặc khi chắc chắn 100% không bao giờ `None`).

#### 4. `Result<T, E>` — Thay thế `try / catch` & Exception

- Rust **không có `try / catch` và không `throw` exception**. Thao tác có thể thất bại sẽ trả về `enum Result<T, E> { Ok(T), Err(E) }` (`Ok` và `Err` đã nạp sẵn mặc định).
- Nhìn chữ ký hàm (ví dụ `Result<u8, String>` hay `Result<(), String>`) biết ngay hàm có thể lỗi và lỗi mang thông tin gì; compiler bắt buộc xử lý `Result`.
- **Phân biệt `Option` vs `Result`:** `Option<T>` dùng khi "không có" là bình thường (tìm không thấy); `Result<T, E>` dùng khi thao tác thất bại và cần biết **lý do lỗi `E`**.
- **Cách xử lý `Result<T, E>`:**
  - `match`, `if let Ok(v) = ...`, `let Ok(v) = ... else { return Err(...); }`: giống `Option`.
  - `.unwrap_or(default)` / `.unwrap_or_else(|err| ...)`: lấy giá trị mặc định (nên dùng `unwrap_or_else` để log lỗi `err`).
  - `.expect("lý do")` / `.unwrap()`: panic nếu gặp `Err` (ưu tiên `expect` hơn `unwrap` vì có lời nhắn rõ ràng khi crash).
  - **Toán tử `?`:** Trong hàm cũng trả về `Result` (hoặc `Option`), đặt `?` cuối biểu thức (`let pct = parse_progress(s)?;`) sẽ tự mở hộp `Ok(v)` hoặc `return Err(e)` ngay lập tức nếu gặp lỗi.
- **Chuyển đổi qua lại:** `Option::ok_or(err)` biến `Option<T>` → `Result<T, E>`; `Result::ok()` biến `Result<T, E>` → `Option<T>` (bỏ chi tiết lỗi).
- **Disjoint Field Borrowing (mượn tách field):** Nếu gọi qua method trung gian `self.find_drink(id)` trả về `&mut DrinkSlot`, compiler khóa **toàn bộ `self`** theo chữ ký method. Nhưng nếu mượn trực tiếp field `self.slots.iter_mut().find(...)` ngay trong hàm, Rust hiểu bạn chỉ khóa `self.slots` và vẫn cho đọc/sửa các field độc lập như `self.balance`, `self.revenue` bình thường.

---

### Bài 4: Collections, Iterators, Test & Error Handling

#### 1. `Vec<T>` (Mảng động trên Heap)

- Tạo: `Vec::new()`, `Vec::with_capacity(n)`, hoặc `vec![1, 2, 3]`.
- Thao tác: `.push(x)`, `.pop() -> Option<T>`, `.remove(idx) -> T`, `.len()`, `.is_empty()`. Hàm chỉ đọc nhận slice `&[T]`.
- **Đọc phần tử:** `&v[i]` sẽ **panic** nếu out-of-bounds; `v.get(i)` trả về **`Option<&T>`** (an toàn tuyệt đối).
- **2 bẫy Ownership:**
  - Không Move được phần tử không `Copy` (như `String`) ra bằng `let s = v[0];` (phải mượn `&v[0]` hoặc lấy ra bằng `.remove(0)` / `.pop()`).
  - Không thể vừa giữ `&v[0]` vừa gọi `v.push(...)` (vì `push` có thể cấp phát lại Heap khiến tham chiếu cũ trỏ vào rác).
- **3 kiểu duyệt `for`:** `&v` (`&T`), `&mut v` (`&mut T`, sửa bằng `*x = ...`), `v` (Move toàn bộ `v`).

#### 2. `HashMap<K, V>` (`use std::collections::HashMap;`)

- `insert(k, v)` **Move** `k` và `v` nếu không phải `Copy`. Đọc bằng `.get(&k) -> Option<&V>` (với key `String` truyền thẳng `&str` tra được). Với value kiểu `Copy` có thể dùng `.get(k).copied().unwrap_or(0)`.
- **Không đảm bảo thứ tự** khi duyệt `for (k, v) in &map`.
- **Entry API (tra bảng băm 1 lần):**
  - `map.entry(key).or_insert(default)` trả về `&mut V` — nếu chưa có key thì chèn `default`, rồi sửa trực tiếp qua `*count += 1;`.
  - Có thể chain `.and_modify(|val| ...).or_insert(init)` để cập nhật khi đã có key hoặc chèn giá trị khởi tạo khi chưa có.
- **Làm key cho `HashMap`:** Kiểu làm key bắt buộc phải có `#[derive(Hash, PartialEq, Eq)]`. Nếu thêm `Clone, Copy` (như enum đơn giản), ta ném thẳng `key` vào `.entry(key)` mà không sợ bị Move mất biến gốc.
- **Mental Model để không lú giữa các hàm Collections:**
  - Tên có `get`, `as_...`: **chỉ mượn** (`&T` hoặc `Option<&T>`), dữ liệu gốc còn nguyên.
  - Tên có `remove`, `pop`, `into_...`: **lấy đứt (Move)** (`T` hoặc `Option<T>`), rút phần tử ra khỏi collection.
  - Ngoặc vuông `v[i]`: có thể **panic**; các hàm `.get()`, `.pop()`: **an toàn** (trả `Option`).
  - `.copied()`: biến `Option<&T>` → `Option<T>` (dùng khi `T` là số/kiểu `Copy`, bỏ con trỏ cho gọn); `.cloned()`: biến `Option<&T>` → `Option<T>` (sao chép Heap khi `T` là `String`).

#### 3. Closures & Iterators (Tư duy Functional & Zero-Cost Abstraction)

- **Closure:** Hàm ẩn danh (anonymous function), cú pháp `|x| x * 2` (tương đương `(x) => x * 2` trong JS). Nếu nhiều tham số: `|a, b| a + b`. Nếu nhiều dòng: `|x| { let y = x + 1; y * 2 }`.
- **Iterator trong Rust là "Lazy" (Lười biếng):** Gọi `.map()`, `.filter()` chỉ tạo ra pipeline định nghĩa cách xử lý chứ **chưa chạy ngay**, không sinh mảng trung gian tốn RAM như JS. Chỉ khi gọi các hàm tiêu thụ (_consuming adapter_ như `.collect()`, `.sum()`, `.count()`, `.find()`) dữ liệu mới được kéo qua pipeline.
- **Bộ 3 Iterator theo Ownership:**
  - `v.iter()` $\to$ duyệt mượn đọc `&T` (mảng gốc giữ nguyên).
  - `v.iter_mut()` $\to$ duyệt mượn sửa `&mut T` (sửa tại chỗ từng phần tử qua `*item = ...`).
  - `v.into_iter()` $\to$ duyệt lấy đứt `T` (Move — `v` gốc bị tiêu thụ, không dùng lại được).
- **Vì sao `.filter()` lại có `&&`?** Vì `filter` chỉ mượn để kiểm tra điều kiện chứ không tiêu thụ phần tử, nên closure của nó luôn nhận thêm một lớp tham chiếu `&Item`. Khi lọc xong, `filter` nhả lại `Item` gốc nguyên vẹn (ví dụ từ `&Order` sang `map` vẫn chỉ là `&Order`).
- **Các adapter phổ biến:**
  - `.map(|x| ...)`: biến đổi từng phần tử.
  - `.filter(|item| ...)`: lọc theo điều kiện (nhận `&item`, trả về `bool`).
  - `.find(|item| ...)`: tìm phần tử đầu tiên thỏa mãn, trả về `Option<&T>` (dừng ngay khi thấy).
  - `.sum()`: tính tổng (yêu cầu kiểu phải cộng được).
  - `.any(|item| ...)` / `.all(|item| ...)`: kiểm tra có ít nhất 1 / tất cả phần tử thỏa mãn (trả về `bool`).
  - `.flat_map(|x| ...)`: vừa map vừa làm phẳng (flatten) các collection lồng nhau.
- **`.collect()` & Kỹ thuật Turbofish `::<...>`:**
  - Gom về `Vec<&str>` không tốn clone: `.map(|item| item.name.as_str()).collect::<Vec<&str>>()`.
- **Thứ tự của `HashMap`:** Rust dùng thuật toán băm SipHash với random seed (`RandomState`) độc lập cho mỗi instance để chống tấn công HashDoS. Do đó hai `HashMap` chứa cùng phần tử có thể in ra thứ tự khác nhau; muốn giữ thứ tự chèn dùng `indexmap`, muốn sắp xếp dùng `BTreeMap`.

#### 4. Xử lý lỗi chuẩn mực: Custom Error Enum & Toán tử `?`

- **Không lạm dụng `Result<T, String>` hay `.unwrap()`:** Chuỗi String không thể so khớp lỗi bằng `match` một cách an toàn. Hãy định nghĩa một `enum` chứa các variant lỗi cụ thể (kèm dữ liệu chi tiết).
- **Toán tử `?` (Try Operator):**
  - Đặt sau biểu thức trả về `Result`: nếu là `Ok(v)` thì mở hộp lấy `v`; nếu là `Err(e)` thì tự động **`return Err(e.into());`** thoát sớm khỏi hàm cha.
  - Tương tự với `Option`: `let v = opt?;` nếu `None` sẽ `return None;`.
  - Điều kiện: Hàm cha phải có kiểu trả về cùng là `Result` (hoặc cùng là `Option`).
- **Các hàm chuyển đổi lỗi "bỏ túi":**
  - `Option` $\to$ `Result`: `.ok_or(err)` hoặc `.ok_or_else(|| err)` (dùng closure tiết kiệm RAM khi tạo lỗi).
  - Đổi kiểu lỗi: `.map_err(|e| MyError::From(e))?`.
  - `Result` $\to$ `Option`: `.ok()` (biến `Ok(v)` $\to$ `Some(v)`, `Err` $\to$ `None`).
- **Expression cuối hàm không cần `?`:** Nếu hàm gọi ở dòng cuối cùng đã trả về đúng kiểu `Result` mà hàm cha yêu cầu, không cần `?` mà để nguyên expression không có dấu `;` để trả thẳng về.

#### 5. Tổ chức Module (`mod`, `pub`, `use`) & Unit Test (`cargo test`)

- **Tư duy Module:** File system trong Rust không tự động import như JS. Mọi file phải được "khai sinh" bằng `mod ten_file;` từ `main.rs` (hoặc module cha).
- **Tầm nhìn (Visibility):** Mặc định mọi thứ là **private**. Thêm `pub` để công khai; `pub(crate)` để dùng nội bộ trong project.
- **Unit Test tích hợp sẵn (Zero-dependency):**
  - Không cần cài thêm thư viện test bên ngoài như Jest/Vitest. Gõ `cargo test` là chạy.
  - Test nằm ngay cuối file nguồn trong block:

    ```rust
    #[cfg(test)]
    mod tests {
        use super::*; // Kéo toàn bộ hàm/struct cha vào (kể cả hàm private!)

        #[test]
        fn test_phep_tinh() {
            assert_eq!(2 + 2, 4);
        }
    }
    ```

  - `#[cfg(test)]`: Chỉ biên dịch khi chạy `cargo test`, bản build chính thức `cargo build --release` sẽ tự động loại bỏ sạch sẽ, không tốn 1 byte RAM nào.
  - Macro kiểm tra: `assert!(cond)`, `assert_eq!(left, right)`, `assert_ne!(left, right)`.
  - Hàm test có thể trả về `Result<(), E>` để dùng toán tử `?` mượt mà bên trong test.

---

### Bài 5: Traits, Generics & Lập trình Đa hình (Polymorphism)

#### 1. Traits & Cú pháp `impl Trait for Type` (So sánh TS Interface & Java)

- **Trait là gì?** Định nghĩa một bộ "hợp đồng hành vi" (contract). Giống `interface` trong TS/Java nhưng tách rời hoàn toàn khỏi định nghĩa dữ liệu `struct`.
- **Cú pháp:**

  ```rust
  trait Summary {
      fn summarize(&self) -> String;
      // Default method (không bắt buộc struct phải ghi đè):
      fn preview(&self) -> String {
          format!("Preview: {}", self.summarize())
      }
  }

  impl Summary for Article {
      fn summarize(&self) -> String { ... }
  }
  ```

- **Orphan Rule (Quy tắc con cừu mồ côi):** Ta chỉ được `impl Trait for Type` khi ít nhất `Trait` hoặc `Type` nằm trong crate của mình (ngăn ngừa xung đột / monkey-patching). Nhưng ta hoàn toàn có thể `impl MyTrait for String` hoặc `impl MyTrait for i32`!
- **`#[derive(...)]`:** Tự động sinh code cài đặt cho các trait chuẩn phổ biến (`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`).
- **`Display` vs `Debug`:**
  - `Debug` (`{:?}`): Dành cho lập trình viên soi ruột object, dùng `#[derive(Debug)]`.
  - `Display` (`{}`): Dành cho người dùng cuối đọc. **Không thể derive**, bắt buộc phải `impl std::fmt::Display for MyType`. Khi đã `impl Display`, struct tự động được tặng kèm method `.to_string()`.
- **`From` và `Into`:** Trait chuyển đổi kiểu dữ liệu an toàn. Nếu cài đặt `impl From<A> for B` thì Rust tự động sinh ngược lại `Into<B> for A`. (Toán tử `?` dùng `From`/`Into` để chuyển đổi error types ngầm định).

#### 2. Generics `<T>` & Trait Bounds (Ràng buộc năng lực)

- **Monomorphization (Đơn hình hóa):** Rust biên dịch Generic thành các hàm mã máy riêng biệt cho từng kiểu cụ thể lúc compile $\to$ **Zero-cost abstraction**, tốc độ chạy nhanh như C, không bị _Type Erasure_ hay boxing chậm chạp như Java.
- **Trait Bounds:** Vì compiler không cho phép thao tác tùy tiện trên `<T>`, ta phải ràng buộc `T` phải có các năng lực (traits) cần thiết:
  - Cú pháp `impl Trait`: `fn show(item: &impl Display)` (gọn, trực quan).
  - Cú pháp `<T: Trait>`: `fn cmp<T: PartialEq>(a: &T, b: &T)` (ép `a` và `b` phải cùng kiểu).
  - Cú pháp `where`: Khi có nhiều trait kết hợp (`+`) hoặc nhiều kiểu generic, đưa xuống cuối cho code trong sáng:
    ```rust
    fn process<T, U>(t: &T, u: &U)
    where
        T: Display + Clone,
        U: Debug + PartialEq,
    { ... }
    ```
- **Generic Struct & Conditional Method:** Có thể viết `struct Container<T> { value: T }` và chỉ `impl<T: Display> Container<T>` cấp thêm method riêng cho những kiểu `T` thỏa mãn điều kiện.
- **Closure Traits (`Fn`, `FnMut`, `FnOnce`):**
  - Trong Rust, hàm nhận closure làm tham số phải dùng generic kèm trait bound:
    - `Fn(&T) -> U`: Closure chỉ mượn đọc `&`, gọi nhiều lần an toàn (dùng trong `filter`, `find`).
    - `FnMut(&mut T) -> U`: Closure có thể mượn sửa `&mut` biến môi trường ngoài, gọi được nhiều lần.
    - `FnOnce(T) -> U`: Closure Move biến ngoài vào thân hàm, chỉ gọi được **đúng 1 lần** duy nhất.

#### 3. Static Dispatch (`impl Trait`) vs Dynamic Dispatch (`Box<dyn Trait>`)

- **Vấn đề kích thước bộ nhớ (Sized):** Rust yêu cầu mọi phần tử trong `Vec<T>` phải có cùng kích thước byte biết trước lúc compile. Các struct khác nhau (`Email`, `Sms`) dù cùng `impl Notification` nhưng có kích thước byte khác nhau nên không thể nhét chung vào `Vec<Notification>`.
- **Static Dispatch (`impl Trait` hoặc `<T: Trait>`):**
  - Compiler nhân bản code lúc compile (Monomorphization).
  - Tốc độ tối đa (zero overhead, inlining), nhưng chỉ nhận **1 kiểu duy nhất** tại mỗi lần gọi.
- **Dynamic Dispatch (`dyn Trait` & `Box<dyn Trait>`):**
  - Dành cho danh sách chứa **nhiều kiểu khác nhau** cùng cài đặt 1 Trait (Heterogeneous collection).
  - Vì kích thước không cố định (_Dynamically Sized Type_ - DST), phải bọc sau con trỏ: `&dyn Trait` hoặc `Box<dyn Trait>`.
  - Con trỏ béo (_Fat pointer_): gồm con trỏ trỏ tới dữ liệu trên Heap + con trỏ trỏ tới bảng ảo (_vtable_) để tìm hàm lúc chạy runtime.
  - Tương tự như `interface` trong Java/TypeScript hay `virtual` function trong C++.

#### 4. Thư viện ngoài Serde, File I/O & CLI Args (Hệ sinh thái chuẩn công nghiệp)

- **Cài crate ngoài:** `cargo add serde --features derive` và `cargo add serde_json`.
- **Serde (Serialize / Deserialize):** Gắn `#[derive(Serialize, Deserialize)]` lên struct/enum.
  - Object $\to$ JSON String: `serde_json::to_string_pretty(&data) -> Result<String, Error>`
  - JSON String $\to$ Object: `serde_json::from_str::<T>(&content) -> Result<T, Error>`
- **Đọc / Ghi file ổ cứng (`std::fs`):**
  - Đọc chuỗi từ file: `std::fs::read_to_string(path) -> Result<String, std::io::Error>`
  - Ghi chuỗi ra file: `std::fs::write(path, content) -> Result<(), std::io::Error>`
  - Kiểm tra file tồn tại: `std::path::Path::new(path).exists()`
- **Đọc tham số dòng lệnh:**
  - `let args: Vec<String> = std::env::args().collect();`
  - `args[0]` là đường dẫn exe, `args[1]` là subcommand (`add`, `list`, `done`...), `args[2]..` là các tham số kèm theo.
  - Hàm nhận tham chiếu danh sách args nên dùng `args: &[String]` (mượn slice 0 chi phí cấp phát) thay vì cố ép thành `Vec<&str>`.
- **Phân biệt `let mut x: &T` vs `let x: &mut T`:**
  - `let task = items.iter_mut().find(...)` trả về `Option<&mut Task>`. Biến `task` ở đây giữ một _tham chiếu có quyền sửa_ (`&mut Task`). Bản thân con trỏ `task` không cần gán lại địa chỉ khác nên KHÔNG cần khai báo `let mut task`, ta vẫn sửa được dữ liệu bên trong `task.done = true;` hoàn toàn hợp lệ!
- **`Option` và `Result` cũng có method `.map()`:** Giống như `Vec`, `opt.map(|s| s.as_str())` biến `Option<String>` thành `Option<&str>` cực kỳ gọn gàng mà không cần `match` cồng kềnh.

---

**Tiếp tục học phần nâng cao:** Xem [**Sổ tay ghi chép kiến thức Nâng cao (note-advanced.vi.md)**](./note-advanced.vi.md)
