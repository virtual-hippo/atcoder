use cargo_snippet::snippet;
use proconio::{input, marker::Chars};

#[snippet("lib_grid")]
#[derive(Clone, Copy)]
pub struct Pos(usize, usize);

#[snippet("lib_grid")]
#[derive(Clone, Copy)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}
#[snippet("lib_grid")]
impl Dir {
    pub fn into_char(&self) -> char {
        match self {
            Dir::Up => 'U',
            Dir::Down => 'D',
            Dir::Left => 'L',
            Dir::Right => 'R',
        }
    }
    pub fn from_char(c: char) -> Self {
        match c {
            'U' => Dir::Up,
            'D' => Dir::Down,
            'L' => Dir::Left,
            'R' => Dir::Right,
            _ => panic!("Invalid direction"),
        }
    }
}
#[snippet("lib_grid")]
impl std::fmt::Display for Dir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.into_char())
    }
}

/// 空きマスを '.', 障害物のあるマスを '#' としたグリッド
#[snippet("lib_grid")]
#[derive(Clone)]
pub struct Grid {
    /// グリッドの行数
    h: usize,
    /// グリッドの列数
    w: usize,
    /// グリッドの状態
    grid: Vec<Vec<char>>,
    /// 現在のポジション
    pos: Pos,
}

#[snippet("lib_grid")]
impl Grid {
    /// 新しいグリッドを作成する
    pub fn new(h: usize, w: usize, pos: Pos) -> Self {
        input! {
            s: [Chars; h],
        }

        Self { h, w, grid: s, pos }
    }

    /// グリッドを90度右回転させる
    pub fn rotate90(&self) -> Self {
        let mut new = vec![vec![' '; self.w]; self.h];
        for i in 0..self.h {
            for j in 0..self.w {
                new[j][self.h - 1 - i] = self.grid[i][j];
            }
        }

        Self { h: self.h, w: self.w, grid: new, pos: self.pos }
    }

    /// グリッドの内容を表示する
    pub fn eprint(&self) {
        for i in 0..self.h {
            for j in 0..self.w {
                eprint!("{}", self.grid[i][j]);
            }
            eprintln!();
        }
    }

    pub fn can_move_pos(&self, dir: Dir) -> bool {
        let Pos(i, j) = self.pos;

        match dir {
            Dir::Up => i > 0 && self.grid[i - 1][j] == '.',
            Dir::Down => i < self.h - 1 && self.grid[i + 1][j] == '.',
            Dir::Left => j > 0 && self.grid[i][j - 1] == '.',
            Dir::Right => j < self.w - 1 && self.grid[i][j + 1] == '.',
        }
    }

    /// 現在地を変更する
    pub fn move_pos(&mut self, dir: Dir) -> Result<(), ()> {
        if !self.can_move_pos(dir) {
            return Err(());
        }

        match dir {
            Dir::Up => self.pos.0 -= 1,
            Dir::Down => self.pos.0 += 1,
            Dir::Left => self.pos.1 -= 1,
            Dir::Right => self.pos.1 += 1,
        }

        Ok(())
    }
}

/// 上下左右の移動を `(方向の文字, 行の移動量, 列の移動量)` で表したもの。
///
/// 添字（0〜3）を「方向の番号」として使う。
/// `visited[i][j][d]` のように方向ごとの状態を持つときや、
/// `DIRS[d].0` で経路を "UDLR" の文字列として復元するときに便利。
#[snippet("lib_neighbors")]
pub const DIRS: [(char, isize, isize); 4] = [('U', -1, 0), ('D', 1, 0), ('L', 0, -1), ('R', 0, 1)];

/// (i, j) の上下左右のうち h×w のグリッド内にあるマスを `(方向の番号, 行, 列)` で返す。
///
/// 方向の番号 `d` は [`DIRS`] の添字。順番は U, D, L, R。
#[snippet("lib_neighbors")]
pub fn neighbors_with_dir(
    i: usize,
    j: usize,
    h: usize,
    w: usize,
) -> impl Iterator<Item = (usize, usize, usize)> {
    DIRS.iter().enumerate().filter_map(move |(d, &(_, di, dj))| {
        let ni = i.checked_add_signed(di)?;
        let nj = j.checked_add_signed(dj)?;
        (ni < h && nj < w).then_some((d, ni, nj))
    })
}

/// (i, j) の上下左右のうち h×w のグリッド内にあるマスを返す。
#[snippet("lib_neighbors")]
pub fn neighbors(i: usize, j: usize, h: usize, w: usize) -> impl Iterator<Item = (usize, usize)> {
    neighbors_with_dir(i, j, h, w).map(|(_, ni, nj)| (ni, nj))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect(i: usize, j: usize, h: usize, w: usize) -> Vec<(usize, usize)> {
        neighbors(i, j, h, w).collect()
    }

    #[test]
    fn neighbors_center_has_four_in_udlr_order() {
        assert_eq!(collect(1, 1, 3, 3), vec![(0, 1), (2, 1), (1, 0), (1, 2)]);
    }

    #[test]
    fn neighbors_corners() {
        assert_eq!(collect(0, 0, 3, 3), vec![(1, 0), (0, 1)]); // 左上
        assert_eq!(collect(0, 2, 3, 3), vec![(1, 2), (0, 1)]); // 右上
        assert_eq!(collect(2, 0, 3, 3), vec![(1, 0), (2, 1)]); // 左下
        assert_eq!(collect(2, 2, 3, 3), vec![(1, 2), (2, 1)]); // 右下
    }

    #[test]
    fn neighbors_edges() {
        assert_eq!(collect(0, 1, 3, 3), vec![(1, 1), (0, 0), (0, 2)]); // 上辺
        assert_eq!(collect(1, 2, 3, 3), vec![(0, 2), (2, 2), (1, 1)]); // 右辺
    }

    #[test]
    fn neighbors_non_square_grid() {
        // 2 行 3 列
        assert_eq!(collect(1, 2, 2, 3), vec![(0, 2), (1, 1)]);
        assert_eq!(collect(0, 1, 2, 3), vec![(1, 1), (0, 0), (0, 2)]);
    }

    #[test]
    fn neighbors_single_row_and_column() {
        assert_eq!(collect(0, 1, 1, 3), vec![(0, 0), (0, 2)]); // 1 行
        assert_eq!(collect(1, 0, 3, 1), vec![(0, 0), (2, 0)]); // 1 列
    }

    #[test]
    fn neighbors_1x1_is_empty() {
        assert_eq!(collect(0, 0, 1, 1), vec![]);
    }

    #[test]
    fn neighbors_count_matches_position() {
        // 4×5 グリッドの全マスで、隣接マスの数 = 4 - (端に接している辺の数)
        let (h, w) = (4, 5);
        for i in 0..h {
            for j in 0..w {
                let on_edge = [i == 0, i == h - 1, j == 0, j == w - 1];
                let expected = 4 - on_edge.iter().filter(|&&b| b).count();
                assert_eq!(neighbors(i, j, h, w).count(), expected, "(i, j) = ({i}, {j})");
            }
        }
    }

    #[test]
    fn neighbors_with_dir_center_returns_udlr() {
        let dirs: String = neighbors_with_dir(1, 1, 3, 3).map(|(d, _, _)| DIRS[d].0).collect();
        assert_eq!(dirs, "UDLR");
    }

    #[test]
    fn neighbors_with_dir_skips_out_of_grid_directions() {
        // 左上の角からは D と R にだけ動ける
        assert_eq!(neighbors_with_dir(0, 0, 3, 3).collect::<Vec<_>>(), vec![(1, 1, 0), (3, 0, 1)]);
    }

    #[test]
    fn neighbors_with_dir_index_matches_dirs_delta() {
        // 返ってきた方向番号 d の移動量を足すと、返ってきたマスに一致する
        let (h, w) = (3, 4);
        for i in 0..h {
            for j in 0..w {
                for (d, ni, nj) in neighbors_with_dir(i, j, h, w) {
                    let (_, di, dj) = DIRS[d];
                    assert_eq!((i as isize + di, j as isize + dj), (ni as isize, nj as isize));
                }
            }
        }
    }

    #[test]
    fn neighbors_equals_neighbors_with_dir_without_dir() {
        let (h, w) = (3, 4);
        for i in 0..h {
            for j in 0..w {
                let a: Vec<_> = neighbors(i, j, h, w).collect();
                let b: Vec<_> =
                    neighbors_with_dir(i, j, h, w).map(|(_, ni, nj)| (ni, nj)).collect();
                assert_eq!(a, b);
            }
        }
    }
}
