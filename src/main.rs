mod lab2;
type Matrix = Vec<Vec<f64>>;
type Vector = Vec<f64>;


fn multiply_matrix(a: &Matrix, b: &Matrix) -> Matrix {
    let rows_a = a.len();
    if rows_a == 0 {
        panic!("Матриця A не може бути порожньою.");
    }
    let cols_a = a[0].len();
    let rows_b = b.len();
    if rows_b == 0 {
        panic!("Матриця B не може бути порожньою.");
    }
    let cols_b = b[0].len();

    if cols_a != rows_b {
        panic!("Неможливо помножити матриці: кількість стовпців A ({}) має дорівнювати кількості рядків B ({}).", cols_a, rows_b); // [cite: 97, 155]
    }

    let mut result = vec![vec![0.0; cols_b]; rows_a];

    for i in 0..rows_a { 
        for j in 0..cols_b { 
            let mut sum = 0.0;
            for k in 0..cols_a { 
                sum += a[i][k] * b[k][j];
            }
            result[i][j] = sum;
        }
    }
    result
}

fn scalar_matrix_mult(matrix: &Matrix, scalar: f64) -> Matrix {
    let rows = matrix.len();
    if rows == 0 {
        return Vec::new();
    }
    let cols = matrix[0].len();

    let mut result = vec![vec![0.0; cols]; rows];

    for i in 0..rows {
        for j in 0..cols {
            result[i][j] = matrix[i][j] * scalar;
        }
    }
    result
}

fn add_matrices(a: &Matrix, b: &Matrix) -> Matrix {
    let rows = a.len();
    if rows == 0 {
        return Vec::new();
    }
    let cols = a[0].len();

    if rows != b.len() || cols != b[0].len() {
        panic!("Неможливо додати матриці: розміри мають бути однаковими.");
    }

    let mut result = vec![vec![0.0; cols]; rows];

    for i in 0..rows {
        for j in 0..cols {
            result[i][j] = a[i][j] + b[i][j];
        }
    }
    result
}

fn scalar_vector_mult(vector: &Vector, scalar: f64) -> Vector {
    let size = vector.len();
    let mut result = vec![0.0; size];

    for i in 0..size {
        result[i] = vector[i] * scalar;
    }
    result
}

fn subtract_vectors(a: &Vector, b: &Vector) -> Vector {
    let size = a.len();

    if size != b.len() {
        panic!("Неможливо відняти вектори: довжини мають бути однаковими.");
    }

    let mut result = vec![0.0; size];

    for i in 0..size {
        result[i] = a[i] - b[i];
    }
    result
}

fn multiply_matrix_vector(matrix: &Matrix, vector: &Vector) -> Vector {
    let m = matrix.len(); 
    let n = vector.len(); 

    if m == 0 || n == 0 || matrix[0].len() != n {
        panic!("Розміри матриці та вектора несумісні для множення."); 
    }

    let mut result = vec![0.0; m]; 

    for i in 0..m { 
        for j in 0..n { 
            result[i] += matrix[i][j] * vector[j]; // [cite: 15, 48]
        }
    }
    result
}

// --- [ГОЛОВНА ФУНКЦІЯ] ---

fn main() {
    // 1. Ініціалізація вихідних даних (конвертація у f64) [cite: 187, 188]

    // Матриця N (4x4)
    let n: Matrix = vec![
        vec![-1.0, 1.0, 0.0, 1.0],
        vec![0.0, 1.0, -2.0, 0.0],
        vec![-1.0, 1.0, 0.0, 2.0],
        vec![-1.0, -2.0, 2.0, 1.0],
    ];

    // Матриця M (4x4)
    let m: Matrix = vec![
        vec![-1.0, 1.0, 3.0, -1.0],
        vec![2.0, 1.0, 2.0, 0.0],
        vec![-1.0, 0.0, 0.0, 2.0],
        vec![-1.0, 2.0, 1.0, 1.0],
    ];

    // Вектор w (4x1)
    let w: Vector = vec![0.0, 1.0, -2.0, -1.0];

    // Вектор y (4x1)
    let y: Vector = vec![2.0, 5.0, -1.0, -2.0];

    println!("--- Лабораторна робота №3: Варіант 18 ---");
    println!("Вираз: (1.1N^2 + M)(3w - y)");

    // 2. Обчислення Матричної Дужки (DM): $1.1N^2 + M$

    // 2.1. N^2 = N * N
    let n_squared = multiply_matrix(&n, &n);
    // println!("\nМатриця N^2:\n{:?}", n_squared);

    // 2.2. 1.1 * N^2
    let scaled_n_squared = scalar_matrix_mult(&n_squared, 1.1);
    // println!("\nМатриця 1.1 * N^2:\n{:?}", scaled_n_squared);

    // 2.3. DM = 1.1N^2 + M
    let dm = add_matrices(&scaled_n_squared, &m);
    println!("\n1. Обчислено Матричну Дужку DM = (1.1N^2 + M):");
    for row in &dm {
        println!("{:?}", row);
    }

    let scaled_w = scalar_vector_mult(&w, 3.0);

    let dv = subtract_vectors(&scaled_w, &y);
    println!("\n2. Обчислено Векторну Дужку DV = (3w - y):");
    println!("{:?}", dv);

    let rv = multiply_matrix_vector(&dm, &dv);

    // 5. Виведення результату
    println!("\n3. Кінцевий результат RV = DM * DV:");
    println!("Результат множення матриці на вектор: {:?}", rv);
}
