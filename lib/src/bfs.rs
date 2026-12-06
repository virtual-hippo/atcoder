use cargo_snippet::snippet;
use std::collections::VecDeque;

#[snippet("lib_bfs")]
pub fn bfs(graph: &Vec<Vec<usize>>, start: usize) -> Vec<i64> {
    let mut dist = vec![-1_i64; graph.len()];
    let mut queue = VecDeque::new();
    queue.push_back(start);
    dist[start] = 0;
    while let Some(pos) = queue.pop_front() {
        for to in graph[pos].iter() {
            if dist[*to] == -1 {
                dist[*to] = dist[pos] + 1;
                queue.push_back(*to);
            }
        }
    }
    dist
}
