fn main()
{
    let n: i32 = 7;
    let a: f32 = 0.0;
    let b: f32 = 3.1415926;
    let h: f32 = (b - a) / ((n - 1) as f32);
    let mut x: f32; let mut fx: f32;

    for i in 1..n+1
    {
        x = a + ((i - 1) as f32) * h;
        fx = x.sin();
        println!("{} {} {}", i, x, fx);
    }
}