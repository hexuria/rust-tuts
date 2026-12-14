// Lesson section 8: Const generics, GATs, marker traits and PhantomData

#[derive(Debug, Clone, Copy, PartialEq)]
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

    fn transpose(&self) -> Matrix<C, R> {
        let mut m = [[0; R]; C];
        for i in 0..R {
            for j in 0..C {
                m[j][i] = self.m[i][j];
            }
        }
        Matrix { m }
    }
}

fn main() {
    let x = Matrix { m: [[1, 2, 3], [4, 5, 6]] };
    println!("{:?}", x.mul(&x.transpose())); // Matrix { m: [[14, 32], [32, 77]] }
}

// expect-stdout:
// Matrix { m: [[14, 32], [32, 77]] }
