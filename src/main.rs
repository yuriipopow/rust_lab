
// З. 1. Знайти суму елементів одновимірного масиву (цикл while).
fn task_1_sum_while(arr: &[i32; 5]) -> i32 {
    let mut sum: i32 = 0;
    let mut i: usize = 0;
    while i < arr.len() {
        sum = sum + arr[i];
        i = i + 1;
    }
    sum
}

// З. 2. Знайти суму елементів одновимірного масиву (цикл for).
fn task_2_print_elements(arr: &[i32; 5]) {
    print!("Array elements (Z. 2): ");
    for i in 0..5 {
        print!("{} ", arr[i]);
    }
    println!();
}

// З. 3. Доступ до елементів масиву за допомогою функції iter().
fn task_3_print_iter(arr: &[i32; 5]) {
    print!("Array elements (Z. 3, iter): ");
    for item in arr.iter() {
        print!("{} ", item);
    }
    println!();
}

// З. 4. Передавання масиву до функції її значеннями (копіювання).
fn task_4_modify_by_value(mut int_arr: [i32; 5]) -> [i32; 5] {
    for i in 0..5 {
        int_arr[i] = 10;
    }
    println!("  Array elements inside task_4_modify_by_value() function:\n  {:?}", int_arr);
    int_arr
}

// З. 5. Передавання масиву до функції через посилання (by reference).
fn task_5_modify_by_reference(int_arr: &mut [i32; 5]) {
    for i in 0..5 {
        int_arr[i] = 10;
    }
    println!("  Array elements inside task_5_modify_by_reference() function:\n  {:?}", int_arr);
}

// З. 6. Програма знаходить найбільший елемент масиву.
fn task_6_find_largest(arr: &[i32; 5]) -> i32 {
    let mut large = arr[0];
    let mut i: usize = 1;
    while i < arr.len() {
        if large < arr[i] {
            large = arr[i]
        }
        i = i + 1;
    }
    large
}

// З. 7. Програма знаходить другий найбільший елемент масиву.
fn task_7_find_second_largest(arr: &[i32; 5]) -> i32 {
    let mut large1: i32 = arr[0];
    let mut large2: i32 = 0;
    let mut i: usize = 1;

    while i < arr.len() {
        if arr[i] > large1 {
            large2 = large1;
            large1 = arr[i];
        } else if arr[i] > large2 {
            large2 = arr[i];
        }
        i = i + 1;
    }
    large2
}

fn main() {
    println!("*** Об'єднане виконання основних завдань ЛР 2 ***");
    println!("--------------------------------------------------");

    // З. 1. Сума елементів (while)
    let arr1: [i32; 5] = [1, 2, 3, 4, 5];
    let sum1 = task_1_sum_while(&arr1);
    println!("Р. 1. Sum of array elements is: {}", sum1);
    println!("(Output: 15)\n");

    // З. 2. Виведення елементів (for index)
    let arr2: [i32; 5] = [1, 2, 3, 4, 5];
    print!("Р. 2. ");
    task_2_print_elements(&arr2);
    println!("(Output: 1 2 3 4 5)\n");

    // З. 3. Виведення елементів (iter)
    let arr3: [i32; 5] = [1, 2, 3, 4, 5];
    print!("Р. 3. ");
    task_3_print_iter(&arr3);
    println!("(Output: 1 2 3 4 5)\n");

    // З. 4. Передача за значенням (копіювання)
    println!("Р. 4. Передавання масиву за значенням:");
    let int_arr_4: [i32; 5] = [1, 2, 3, 4, 5];
    let _ = task_4_modify_by_value(int_arr_4); // Модифікація відбувається на копії
    println!("  Array elements inside main() function:\n  {:?}", int_arr_4);
    println!("(Output main: [1, 2, 3, 4, 5])\n");

    // З. 5. Передача за посиланням
    println!("Р. 5. Передавання масиву за посиланням:");
    let mut int_arr_5 = [1, 2, 3, 4, 5];
    task_5_modify_by_reference(&mut int_arr_5); // Модифікація оригінального масиву
    println!("  Array elements inside main() function:\n  {:?}", int_arr_5);
    println!("(Output main: [10, 10, 10, 10, 10])\n");

    // З. 6. Найбільший елемент
    let arr6: [i32; 5] = [1, 2, 23, 4, 5];
    let large6 = task_6_find_largest(&arr6);
    println!("Р. 6. Largest element is: {}", large6);
    println!("(Output: 23)\n");

    // З. 7. Другий найбільший елемент
    let arr7: [i32; 5] = [13, 18, 23, 14, 12];
    let large2_7 = task_7_find_second_largest(&arr7);
    println!("Р. 7. Second largest element is: {}", large2_7);
    println!("(Output: 18)\n");
}