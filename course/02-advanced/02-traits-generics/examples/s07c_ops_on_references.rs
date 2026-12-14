// Lesson section 7: Operator and conversion traits

use std::ops::Add;

#[derive(Debug, Clone, PartialEq)]
struct Matrix {
    data: Vec<f64>,
}

impl Add<&Matrix> for &Matrix {
    type Output = Matrix;
    fn add(self, o: &Matrix) -> Matrix {
        Matrix {
            data: self.data.iter().zip(&o.data).map(|(a, b)| a + b).collect(),
        }
    }
}

fn main() {
    let m = Matrix { data: vec![1.0, 2.0] };
    let n = &m + &m;
    println!("{:?} {:?}", m, n);
    // Matrix { data: [1.0, 2.0] } Matrix { data: [2.0, 4.0] }
}

// expect-stdout:
// Matrix { data: [1.0, 2.0] } Matrix { data: [2.0, 4.0] }
