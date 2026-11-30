fn main() {
    // ```
    // size_t strlen(const char *s);
    //
    // int strlonger(char *s, char *t) {
    //   return strlen(s) - strlen(t) > 0
    // }
    // ```
    //
    // A + B. `strlonger` would be incorrect when `strlen(t) > strlen(s)`, as
    // overflowed `unsigned` would become a max number.
    // C. We can just do `strlen(s) > strlen(t)` directly.
}
