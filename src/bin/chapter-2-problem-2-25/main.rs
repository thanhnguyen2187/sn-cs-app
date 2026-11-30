fn main() {
    // ```
    // float sum_elements(float a[], unsigned length) {
    //   int i;
    //   float result = 0;
    //
    //   for (i = 0; i <= length - 1; i++) {
    //      result += a[i];
    //   }
    //   return result;
    // }
    // ```
    //
    // There is a problem with the code because `length` is unsigned, so when
    // `0` is input, the condition check `i <= length - 1` would be true, and
    // `a[i]` is `a[0]` would be accessing an invalid location.
}
