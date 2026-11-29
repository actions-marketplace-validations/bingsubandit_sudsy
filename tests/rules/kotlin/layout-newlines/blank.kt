val a = 1
// about b
^ blank-line-between-declarations
val b = 2

@Deprecated("x")
fun c() {}

fun d(x: Int, y: Int,
//    ^ newline-wrapping
      z: Int, w: Int) {
//            ^ newline-wrapping
}
