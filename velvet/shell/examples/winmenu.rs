//! cargo run -p velvet-shell --example winmenu   Prints what Windows offers on the desktop. With `probar` it also makes a text file there.
use velvet_shell::extra::winmenu::{Do, Node, open};

fn show(l: &[Node], n: usize) {
    for i in l {
        match i {
            Node::Group(t, l) => {
                println!("{}{t} >", "    ".repeat(n));
                show(l, n + 1);
            }
            i => println!("{}{i:?}", "    ".repeat(n)),
        }
    }
}

fn main() {
    let (tx, rx) = std::sync::mpsc::channel();
    let t = std::time::Instant::now();
    let tell = open(move |l| tx.send(l).unwrap());
    let list = rx.recv_timeout(std::time::Duration::from_secs(20)).unwrap();
    show(&list, 0);
    println!("{} ms", t.elapsed().as_millis());
    if std::env::args().nth(1).as_deref() == Some("probar") {
        // The same size and grid there were, and a new text file.
        fn all(l: &[Node]) -> Vec<Node> {
            l.iter().flat_map(|n| if let Node::Group(_, l) = n { all(l) } else { vec![n.clone()] }).collect()
        }
        for n in all(&list) {
            if let Node::Item { verb, on, run, .. } = n
                && (verb == ".txt" || run == Do::Refresh || (on && matches!(run, Do::Size(_))))
            {
                println!("{run:?}");
                tell.send(run).unwrap();
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
}
