well, I have implemented it, this is the code, but I am not sure if i adapted properly, because i have used as reference this and adapted it to my case https://doc.rust-lang.org/std/collections/binary_heap/. Here is the code as wellfn find_routes<M: Map, W: Fn(Round) -> Direction>(
    map: &M,
    from: Cell,
    targets: &[Cell],
    round: Round,
    wind: W,
    blocked: &[Cell],
    allow_rocks: bool,
) -> Vec<Route> {
    let mut best = vec![Route::new(Decision::Hold, from, 0)];
    let mut queue = BinaryHeap::from([Reverse((0, from))]);
    let mut routes = Vec::new();
    while let Some(Reverse((rounds, cell))) = queue.pop() {
        let current = match index(&best, cell) {
            None => continue,
            Some(index) => best[index],
        };
        if rounds > current.rounds {
            continue;
        }
        if targets.contains(&cell) {
            routes.push(current);
            if routes.len() == targets.len() {
                break;
            }
        }
        let cur_round = round + rounds;
        for direction in DIRECTIONS {
            let next = cell.neighbour(direction);
            if !can_enter(map, next, blocked, allow_rocks) {
                continue;
            }
            let mut departure = cur_round;
            // wind against wait
            while departure < cur_round + MAX_WAIT && direction.relative_angle(wind(departure)) == 3 {
                departure += 1;
            }
            if departure == cur_round + MAX_WAIT {
                continue;
            }
            let first_step = if cell != from {
                current.step_one
            } else if departure == round {
                Decision::Move(next)
            } else {
                Decision::Hold
            };
            let route = Route::new(first_step, next, departure - round + 1);
            match index(&best, next) {
                Some(old) if best[old].rounds <= route.rounds => continue,
                Some(old) => best[old] = route,
                None => best.push(route),
            }
            queue.push(Reverse((route.rounds, next)));
        }
    }
    routes
}. cargo command works, i have also used fmt, but i want to make some tests because i am not sure if the logic breaks. also i don t know if you are allowed to tell me if the logic breaks or not, so let s not risk it.  I am thinking for tests to do the following, would that be a good direction? tests:  one test to see when wind from behind i move one cell per round. to test with the wing from front, if it takes double the rounds because of the zig zag. to test that when there is a cliff, route is around but not through it. a test that checks once that i cross the rock if llowed, and that i don t cross it if allowed. lastly, that a single call returns a route to each target
