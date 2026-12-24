use std::{
    collections::BinaryHeap,
    ops::{Add, RangeInclusive, Sub},
    unreachable,
};

use crate::{
    solver::Solver,
    utils::{Direction, generate_benchmark},
};

macro_rules! generate_strongly_typed_index {
    ($index:ident) => {
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Eq, Ord)]
        struct $index(usize);
        impl $index {
            fn abs_diff(&self, other: Self) -> usize {
                self.0.abs_diff(other.0)
            }
        }

        impl Sub<usize> for $index {
            type Output = Self;

            fn sub(self, rhs: usize) -> Self {
                Self(self.0 - rhs)
            }
        }

        impl Add<usize> for $index {
            type Output = Self;

            fn add(self, rhs: usize) -> Self {
                Self(self.0 + rhs)
            }
        }
    };
}

generate_strongly_typed_index!(Row);
generate_strongly_typed_index!(Col);

#[derive(Clone, Copy, Debug)]
struct Position2D {
    col: Col,
    row: Row,
}

impl From<&str> for Position2D {
    fn from(value: &str) -> Self {
        let (col, row) = value.split_once(',').unwrap();
        let (col, row) = (Col(col.parse().unwrap()), Row(row.parse().unwrap()));

        Self { col, row }
    }
}

#[derive(Debug)]
struct Segment {
    from: Position2D,
    to: Position2D,
}

impl Segment {
    fn get_direction(&self) -> Direction {
        if self.from.col < self.to.col {
            Direction::Right
        } else if self.from.col > self.to.col {
            Direction::Left
        } else if self.from.row < self.to.row {
            Direction::Down
        } else if self.from.row > self.to.row {
            Direction::Up
        } else {
            unreachable!("Zero segments are not allowed!")
        }
    }

    fn rows(&self) -> RangeInclusive<Row> {
        if self.from.row <= self.to.row {
            self.from.row..=self.to.row
        } else {
            self.to.row..=self.from.row
        }
    }

    fn cols(&self) -> RangeInclusive<Col> {
        if self.from.col <= self.to.col {
            self.from.col..=self.to.col
        } else {
            self.to.col..=self.from.col
        }
    }

    fn is_horizontal(&self) -> bool {
        self.from.row == self.to.row
    }

    fn is_vertical(&self) -> bool {
        self.from.col == self.to.col
    }
}

struct Figure {
    segments: Vec<Segment>,
}

impl Figure {
    fn new(tile_positions: &[Position2D]) -> Self {
        let mut segments = Vec::new();
        // Iterates through all two-adjacent points, including the last tile wrapping back to the first tile.
        for (pos1, pos2) in tile_positions.iter().zip(
            tile_positions
                .iter()
                .skip(1)
                .chain(tile_positions[..1].iter()),
        ) {
            segments.push(Segment {
                from: *pos1,
                to: *pos2,
            });
        }

        Self { segments }
    }

    /// The goal here is to build a figure that directly envelopes a given figure. That enveloping figure is one-layer deep,
    /// i.e. we do not build a figure that is indefinitely deep. The intuition is that if a rectangle candidate ever crosses
    /// a line in the immediate surrounding figure, then that rectangle must definitely be invalidated.
    fn build_immediate_surrounding_figure(original_figure: Figure) -> Self {
        // The other valid starting point was {Col(97_812) Row(50_304)}, but that starting point resulted in the
        // immediate enclosed figure, not immediate surrounding figure. I found these two points by looking at the shape
        // of the first and last segment in the figure. I then calculated the periphery of the figure, of the figure starting
        // at the current start position, and of the figure starting at the alternative start position. I respectively got
        // a periphery of 586_804 tiles, 586_812 tiles (8 more tiles), and 586_796 tiles (8 fewer tiles). Geometrically, the
        // surrounding figure must have a bigger periphery, and likewise the enclosed figure must have a smaller periphery.
        // Therefore, we know that this start position is the right one to generate the immediate surrounding figure.
        // Note that I have written verification logic (since removed) to make sure that the surrounding figure never ended up
        // colliding at any point with the actual figure, and also that all segments maintain orthogonality properties.
        const SURROUNDING_FIGURE_START_POSITION: Position2D = Position2D {
            col: Col(97_814),
            row: Row(50_306),
        };
        let mut curr_surrounding_figure_position = SURROUNDING_FIGURE_START_POSITION;
        let mut surrounding_figure = Vec::with_capacity(original_figure.segments.len());

        // We build the surrounding figure in the same order as the original figure. The Nth segment will follow the same direction
        // as the Nth segment in the original figure, but its length might be slightly shorter/longer in order to not intersect with
        // the N+1th segment of the original figure. This way, we guarantee that the surrounding figure never collides with the
        // actual figure, and we know that it as closely enveloping the original figure as possible.
        let mut two_figure_segments = original_figure.segments.windows(2);
        while let Some([curr_figure_segment, next_figure_segment]) = two_figure_segments.next() {
            let mut next_surrounding_figure_position = curr_surrounding_figure_position;
            match curr_figure_segment.get_direction() {
                Direction::Right => {
                    if next_figure_segment
                        .rows()
                        .contains(&next_surrounding_figure_position.row)
                    {
                        next_surrounding_figure_position.col = curr_figure_segment.to.col - 1;
                    } else {
                        next_surrounding_figure_position.col = curr_figure_segment.to.col + 1;
                    }
                }
                Direction::Left => {
                    if next_figure_segment
                        .rows()
                        .contains(&next_surrounding_figure_position.row)
                    {
                        next_surrounding_figure_position.col = curr_figure_segment.to.col + 1;
                    } else {
                        next_surrounding_figure_position.col = curr_figure_segment.to.col - 1;
                    }
                }
                Direction::Up => {
                    if next_figure_segment
                        .cols()
                        .contains(&next_surrounding_figure_position.col)
                    {
                        next_surrounding_figure_position.row = curr_figure_segment.to.row + 1;
                    } else {
                        next_surrounding_figure_position.row = curr_figure_segment.to.row - 1;
                    }
                }
                Direction::Down => {
                    if next_figure_segment
                        .cols()
                        .contains(&next_surrounding_figure_position.col)
                    {
                        next_surrounding_figure_position.row = curr_figure_segment.to.row - 1;
                    } else {
                        next_surrounding_figure_position.row = curr_figure_segment.to.row + 1;
                    }
                }
            }

            surrounding_figure.push(Segment {
                from: curr_surrounding_figure_position,
                to: next_surrounding_figure_position,
            });
            curr_surrounding_figure_position = next_surrounding_figure_position;
        }

        // Finally, add the last segment connecting back to the start position.
        surrounding_figure.push(Segment {
            from: curr_surrounding_figure_position,
            to: SURROUNDING_FIGURE_START_POSITION,
        });

        Self {
            segments: surrounding_figure,
        }
    }

    fn get_figure_lines(self) -> FigureLines {
        let mut horizontal_lines = Vec::new();
        let mut vertical_lines = Vec::new();

        for surrounding_segment in self.segments {
            if surrounding_segment.is_horizontal() {
                horizontal_lines.push((surrounding_segment.from.row, surrounding_segment.cols()));
            } else if surrounding_segment.is_vertical() {
                vertical_lines.push((surrounding_segment.from.col, surrounding_segment.rows()));
            } else {
                unreachable!("Segment must either be horizontal or vertical!")
            }
        }

        horizontal_lines.sort_unstable_by_key(|(row, _)| *row);
        vertical_lines.sort_unstable_by_key(|(col, _)| *col);

        FigureLines {
            horizontal_lines,
            vertical_lines,
        }
    }
}

struct FigureLines {
    /// Horizontal and vertical lines are sorted by the first field (row and col respectively).
    horizontal_lines: Vec<(Row, RangeInclusive<Col>)>,
    vertical_lines: Vec<(Col, RangeInclusive<Row>)>,
}

impl FigureLines {
    /// Returns true if any of the `segments` collide with any line in the figure. Specifically,
    /// we check for collisions in `horizontal_lines` when checking for a vertical segment, and
    /// `vertical_lines` for an horizontal segment.
    fn has_collision_with_any_segment(&self, segments: &[Segment]) -> bool {
        for segment in segments {
            if segment.is_horizontal() {
                let segment_cols = segment.cols();
                let vertical_lines_of_interest_start = self
                    .vertical_lines
                    .partition_point(|(col, _)| col < segment_cols.start());
                if self.vertical_lines[vertical_lines_of_interest_start..]
                    .iter()
                    .take_while(|(col, _)| col <= segment_cols.end())
                    .any(|(_, rows_of_vertical_line)| {
                        rows_of_vertical_line.contains(&segment.from.row)
                    })
                {
                    return true;
                }
            } else if segment.is_vertical() {
                let segment_rows = segment.rows();
                let horizontal_lines_of_interest_start = self
                    .horizontal_lines
                    .partition_point(|(row, _)| row < segment_rows.start());
                if self.horizontal_lines[horizontal_lines_of_interest_start..]
                    .iter()
                    .take_while(|(row, _)| row <= segment_rows.end())
                    .any(|(_, cols_of_horizontal_line)| {
                        cols_of_horizontal_line.contains(&segment.from.col)
                    })
                {
                    return true;
                }
            } else {
                unreachable!("A segment must either be horizontal or vertical!");
            }
        }

        false
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct RectangleCandidate {
    /// The area is the first field so that it is sorted first.
    area: usize,
    // These two tiles are indices into `tile_positions`.
    first_tile_index: usize,
    second_tile_index: usize,
}
struct RectangleGenerator<'a> {
    // Candidates are stored in a max-heap, so candidates with a max area are popped first.
    candidates: BinaryHeap<RectangleCandidate>,
    tile_positions: &'a [Position2D],
}

impl<'a> RectangleGenerator<'a> {
    fn new(tile_positions: &'a [Position2D]) -> Self {
        let num_tiles = tile_positions.len();
        let mut candidates = Vec::with_capacity(num_tiles * (num_tiles - 1) / 2);
        for i in 0..(num_tiles - 1) {
            for j in (i + 1)..num_tiles {
                let length = tile_positions[i].row.abs_diff(tile_positions[j].row) + 1;
                let height = tile_positions[i].col.abs_diff(tile_positions[j].col) + 1;

                candidates.push(RectangleCandidate {
                    area: length * height,
                    first_tile_index: i,
                    second_tile_index: j,
                });
            }
        }

        Self {
            candidates: BinaryHeap::from(candidates),
            tile_positions,
        }
    }

    fn find_max_rectangle_area(mut self, surrounding_figure_lines: &FigureLines) -> usize {
        while let Some(RectangleCandidate {
            area,
            first_tile_index,
            second_tile_index,
        }) = self.candidates.pop()
        {
            let first_tile = self.tile_positions[first_tile_index];
            let second_tile = self.tile_positions[second_tile_index];

            let rectangle_segments = [
                Segment {
                    from: first_tile,
                    to: Position2D {
                        col: second_tile.col,
                        row: first_tile.row,
                    },
                },
                Segment {
                    from: second_tile,
                    to: Position2D {
                        col: first_tile.col,
                        row: second_tile.row,
                    },
                },
                Segment {
                    from: first_tile,
                    to: Position2D {
                        col: first_tile.col,
                        row: second_tile.row,
                    },
                },
                Segment {
                    from: second_tile,
                    to: Position2D {
                        col: second_tile.col,
                        row: first_tile.row,
                    },
                },
            ];

            if surrounding_figure_lines.has_collision_with_any_segment(&rectangle_segments) {
                continue;
            }

            return area;
        }

        unreachable!("Should find a valid rectangle prior!");
    }
}

pub struct SolverImpl {}

impl Solver for SolverImpl {
    fn solve_part1(file: &str) {
        let tile_positions: Vec<_> = file.lines().map(Position2D::from).collect();
        let num_tiles = tile_positions.len();
        let mut max_area = 0;

        for i in 0..(num_tiles - 1) {
            for j in (i + 1)..num_tiles {
                let new_area = (tile_positions[i].col.abs_diff(tile_positions[j].col) + 1)
                    * (tile_positions[i].row.abs_diff(tile_positions[j].row) + 1);
                max_area = max_area.max(new_area);
            }
        }

        println!("{max_area}");
    }

    fn solve_part2(file: &str) {
        let tile_positions: Vec<_> = file.lines().map(Position2D::from).collect();
        let figure = Figure::new(&tile_positions);
        let surrounding_figure_lines =
            Figure::build_immediate_surrounding_figure(figure).get_figure_lines();
        let rectangle_generator = RectangleGenerator::new(&tile_positions);
        println!(
            "Max valid area is: {}",
            rectangle_generator.find_max_rectangle_area(&surrounding_figure_lines)
        );
    }
}

generate_benchmark!(day09);
