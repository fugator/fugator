fn main() {
    let mut args = std::env::args().skip(1);
    let (file, out) = (args.next().unwrap(), args.next().unwrap());
    let text = std::fs::read_to_string(&file).unwrap();
    let graph = fugator::graph::of_text(&text).expect("readable");
    let layout = fugator::graph::Layout::of(&graph);
    std::fs::write(out, fugator::graph::svg(&graph, &layout)).unwrap();
}
