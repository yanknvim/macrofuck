# macrofuck
BrainfuckをRustのマクロ内で実行します。

# Usage
```rust
use macrofuck::bf;

fn main() {
    bf!(++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.>++.);
    // print "Hello World!"
}
```

