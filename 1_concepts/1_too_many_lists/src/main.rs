// use too_many_lists::first::{List, Node};

fn main() {
    // let list: List = List{head: Link{Box::new(Node {
    //     elem: 1,
    //     next: List::More(Box::new(Node {
    //         elem: 2,
    //         next: List::Empty,
    //     })),
    // }));
    // println!("{:?}", list);

    unsafe {
        let mut data = 10;
        let ref1 = &mut data;
        // let ref2 = &mut *ref1;
        let ptr2 = ref1 as *mut _;

        *ref1 += 1;
        *ptr2 += 2;
        println!("{}", data);
    }
}
