macro_rules! generate_benchmark {
    ($day:ident) => {
        use paste::paste;

        paste! {
            #[cfg(test)]
            mod tests {
                use super::*;
                use test::Bencher;

                #[bench]
                fn [<bench_ $day _part1>](b: &mut Bencher) {
                    let file = std::fs::read_to_string(concat!("src/", stringify!($day), "/input.txt")).unwrap();

                    b.iter(|| SolverImpl::solve_part1(&file));
                }

                #[bench]
                fn [<bench_ $day _part2>](b: &mut Bencher) {
                    let file = std::fs::read_to_string(concat!("src/", stringify!($day), "/input.txt")).unwrap();

                    b.iter(|| SolverImpl::solve_part2(&file));
                }
            }
        }
    };
}
pub(crate) use generate_benchmark;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}
