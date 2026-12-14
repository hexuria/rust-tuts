// Lesson section 8: Const generics, GATs, marker traits and PhantomData
// expect-error: E0308
// A 2 by 3 matrix times a 2 by 3 matrix: the inner dimensions differ.

struct Matrix<const R: usize, const C: usize> {
    m: [[i32; C]; R],
}

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn mul<const K: usize>(&self, o: &Matrix<C, K>) -> Matrix<R, K> {
        let mut m = [[0; K]; R];
        for i in 0..R {
            for j in 0..K {
                for k in 0..C {
                    m[i][j] += self.m[i][k] * o.m[k][j];
                }
            }
        }
        Matrix { m }
    }
}

fn main() {
    let x = Matrix { m: [[1, 2, 3], [4, 5, 6]] };
    let _ = x.mul(&x);
}
