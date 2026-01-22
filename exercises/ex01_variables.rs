// 这里的函数将用于验证你的工作
fn practice() -> (i32, i32) {
    // 任务 1: 声明一个名为 `x` 的不可变变量并赋值为 5
    // let x = ?;
    let x = 5; // 示例修复 (实际让学生自己做时可以留空)

    // 任务 2: 声明一个名为 `y` 的可变变量并赋值为 10
    // let ? y = ?;
    let mut y = 10;

    // 任务 3: 修改 `y` 的值为 20
    y = 20;

    (x, y)
}

fn main() {
    let (x, y) = practice();
    println!("x: {}, y: {}", x, y);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variables_score() {
        let (x, y) = practice();
        assert_eq!(x, 5, "x 的值应该是 5");
        assert_eq!(y, 20, "y 的值应该是 20 (修改后)");
        println!("恭喜！你已完成变量练习！ 得分: 10/10");
    }
}

