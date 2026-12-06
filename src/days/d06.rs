use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

use crate::util::read_input;

static TARGET_ID: &str = "2026";
static A_POSITION: (u32, u32) = (47, 30);
static B_POSITION: (u32, u32) = (29, 59);
static C_POSITION: (u32, u32) = (56, 35);
struct GraphNode<T> {
    pub parents: Vec<Rc<RefCell<GraphNode<T>>>>,
    pub value: T,
    pub children: Vec<Rc<RefCell<GraphNode<T>>>>,
}

type AnchorPoint = ((u32, u32), u32);

#[allow(clippy::to_string_trait_impl)]
impl<T> ToString for GraphNode<T>
where
    T: ToString,
{
    fn to_string(&self) -> String {
        let parents = self
            .parents
            .iter()
            .map(|p| p.borrow().value.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let children = self
            .children
            .iter()
            .map(|p| p.borrow().value.to_string())
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{parents} <-- {value} --> {children}",
            value = self.value.to_string()
        )
    }
}

impl<T> GraphNode<T> {
    pub fn new(value: T) -> Self {
        Self {
            parents: Vec::new(),
            value,
            children: Vec::new(),
        }
    }
}

pub fn solve_1() -> String {
    let input = read_input(6, false);
    let graph = build_graph(input);

    println!("Built graph:");
    for node in &graph {
        println!("{}", node.borrow().to_string());
    }

    find_graph_center(graph).expect("Wasn't able to find graph center")
}

pub fn solve_2() -> String {
    let input = read_input(6, false);
    let graph = build_graph(input);

    let a = graph
        .iter()
        .find(|n| n.borrow().value == "1")
        .expect("Unable to find graph node with id 1");
    let b = graph
        .iter()
        .find(|n| n.borrow().value == "2")
        .expect("Unable to find graph node with id 2");
    let c = graph
        .iter()
        .find(|n| n.borrow().value == "3")
        .expect("Unable to find graph node with id 3");

    let mut a_dist_map = HashMap::new();
    build_distances_map(&a.borrow(), 0, &mut a_dist_map);
    let mut b_dist_map = HashMap::new();
    build_distances_map(&b.borrow(), 0, &mut b_dist_map);
    let mut c_dist_map = HashMap::new();
    build_distances_map(&c.borrow(), 0, &mut c_dist_map);

    let a_dist = a_dist_map
        .get(TARGET_ID)
        .expect("Unable to find target node in distances map");
    let b_dist = b_dist_map
        .get(TARGET_ID)
        .expect("Unable to find target node in distances map");
    let c_dist = c_dist_map
        .get(TARGET_ID)
        .expect("Unable to find target node in distances map");

    let result = triangulate(
        (A_POSITION, *a_dist),
        (B_POSITION, *b_dist),
        (C_POSITION, *c_dist),
    );

    format!("{result:?}")
}

// Returns ALL nodes with built up relations
fn build_graph(input: Vec<String>) -> Vec<Rc<RefCell<GraphNode<String>>>> {
    let mut nodes_registry = HashMap::<&str, Rc<RefCell<GraphNode<String>>>>::new();
    for row in &input {
        if let Some((from, to_list)) = row.split_once("-") {
            let tos: Vec<&str> = to_list.split(",").collect();
            {
                // Firstly, insert FROM
                nodes_registry
                    .entry(from)
                    .or_insert(Rc::new(RefCell::new(GraphNode::new(from.to_owned()))));

                // Then, insert all TOs
                for to in &tos {
                    nodes_registry
                        .entry(to)
                        .or_insert(Rc::new(RefCell::new(GraphNode::new((*to).to_owned()))));
                }
            }

            // And finally, implement a hack to comply with borrow checker
            let from_node = nodes_registry.remove(from).unwrap();
            for to in &tos {
                if let Some(to_node) = nodes_registry.remove(*to) {
                    from_node.borrow_mut().children.push(to_node.clone());
                    to_node.borrow_mut().parents.push(from_node.clone());
                    nodes_registry.insert(*to, to_node);
                }
            }
            nodes_registry.insert(from, from_node);
        } else {
            panic!("Unexpected shape of input row: {row}");
        }
    }

    nodes_registry.into_values().collect()
}

fn build_distances_map(
    node: &GraphNode<String>,
    current_distance: u32,
    distances_map: &mut HashMap<String, u32>,
) {
    if let Some(existing_distance) = distances_map.get(&node.value)
        && *existing_distance <= current_distance
    {
        return;
    }

    distances_map.insert(node.value.clone(), current_distance);

    for p in &node.parents {
        build_distances_map(&p.borrow(), current_distance + 1, distances_map);
    }

    for c in &node.children {
        build_distances_map(&c.borrow(), current_distance + 1, distances_map);
    }
}

fn find_graph_center(graph: Vec<Rc<RefCell<GraphNode<String>>>>) -> Option<String> {
    let corners: Vec<_> = graph
        .iter()
        .filter(|np| {
            let n = np.borrow();
            let total_links = n.parents.len() + n.children.len();
            total_links == 2
        })
        .collect();
    assert!(
        corners.len() == 4,
        "Graph built incorrectly: expected 4 corners, but found {}",
        corners.len()
    );

    let corners_distances: Vec<_> = corners
        .iter()
        .map(|c| {
            let mut dist_map = HashMap::new();
            build_distances_map(&c.borrow(), 0, &mut dist_map);
            dist_map
        })
        .collect();

    for node in &graph {
        let val = &node.borrow().value;

        let one_distance = corners_distances[0].get(val);
        let is_equal_distance = corners_distances
            .iter()
            .fold(one_distance, |acc, cd| match acc {
                Some(acc_dist) => cd.get(val).filter(|&corner_dist| *acc_dist == *corner_dist),
                None => None,
            })
            .is_some();

        if is_equal_distance {
            return Some(val.clone());
        }
    }

    None
}

// TODO: Mystery: for some reason, triangulation returns multiple results. Is that because of grid's granularity?
fn triangulate(a: AnchorPoint, b: AnchorPoint, c: AnchorPoint) -> Vec<(u32, u32)> {
    let pos_from_a: Vec<(u32, u32)> = generate_possible_target_positions(a.0, a.1);
    let pos_from_b: HashSet<(u32, u32)> = generate_possible_target_positions(b.0, b.1)
        .into_iter()
        .collect();
    let pos_from_c: HashSet<(u32, u32)> = generate_possible_target_positions(c.0, c.1)
        .into_iter()
        .collect();

    let mut result = Vec::new();
    for pos in &pos_from_a {
        if pos_from_b.contains(pos) && pos_from_c.contains(pos) {
            result.push(*pos);
        }
    }

    result
}

fn generate_possible_target_positions(
    anchor_position: (u32, u32),
    distance_to_target: u32,
) -> Vec<(u32, u32)> {
    let (ax, ay) = anchor_position;

    let mut result = Vec::new();
    for dx in 0..=distance_to_target {
        let dy = distance_to_target - dx;
        let plus_x = ax.checked_add(dx);
        let minus_x = ax.checked_sub(dx);

        let plus_y = ay.checked_add(dy);
        let minus_y = ay.checked_sub(dy);

        if let Some(res) = plus_x.zip(plus_y) {
            result.push(res);
        }
        if let Some(res) = plus_x.zip(minus_y) {
            result.push(res);
        }
        if let Some(res) = minus_x.zip(plus_y) {
            result.push(res);
        }
        if let Some(res) = minus_x.zip(minus_y) {
            result.push(res);
        }
    }

    result
}
