// use too_many_lists::first::{List, Node};

//use std::cell::UnsafeCell;

fn main() {
    // let list: List = List{head: Link{Box::new(Node {
    //     elem: 1,
    //     next: List::More(Box::new(Node {
    //         elem: 2,
    //         next: List::Empty,
    //     })),
    // }));
    // println!("{:?}", list);

    // unsafe {
    //     let mut data = 10;
    //     let ref1 = &mut data;
    //     // let ref2 = &mut *ref1;
    //     let ptr2 = ref1 as *mut _;
    //
    //     *ref1 += 1;
    //     *ptr2 += 2;
    //     println!("{}", data);
    // }

    // unsafe {
    //     let mut data = [0; 10];
    //
    //     let slice1 = &mut data[..];
    //     let (slice2_at_0, slice3_at_1) = slice1.split_at_mut(1);
    //
    //     let ref1_at_0 = &mut slice2_at_0[0];
    //     let ref2_at_1 = &mut slice3_at_1[0];
    //     let ptr3_at_0 = ref1_at_0 as *mut i32;
    //     let ptr4_at_1 = ref2_at_1 as *mut i32;
    //
    //     *ptr4_at_1 += 7;
    //     *ptr3_at_0 += 6;
    //     *ref2_at_1 += 5;
    //     *ref1_at_0 += 4;
    //
    //     println!("{:?}", &data[..]);
    // }

    // unsafe {
    //     let mut data = 10;
    //     let mref1 = &mut data;
    //     let ptr2 = mref1 as *mut i32;
    //     let sref3 = &*mref1;
    //     //let ptr4 = sref3 as *const i32 as *mut i32;
    //
    //     //opaque_read(&*ptr4);
    //     *ptr2 += 2;
    //     opaque_read(sref3);
    //     //*ptr2 += 2;
    //     *mref1 += 1;
    //
    //     opaque_read(&data);
    // }

    // unsafe {
    //     let mut data = UnsafeCell::new(10);
    //     let mref1 = data.get_mut();
    //     let ptr2 = mref1 as *mut i32;
    //     let sref3 = &*ptr2;
    //
    //     *ptr2 += 2;
    //     opaque_read(sref3);
    //     *mref1 += 1;
    //
    //     println!("{}", *data.get());
    // }

    // fn testing_interior_mutability() {
    //     unsafe {
    //         let mut data = UnsafeCell::new(10);
    //         let mref1 = &mut data;
    //         let ptr2 = mref1.get();
    //         let sref3 = &*mref1;
    //
    //         *ptr2 += 2;
    //         opaque_read(&*sref3.get());
    //         *sref3.get() += 3;
    //         *mref1.get() += 1;
    //
    //         println!("{}", *data.get());
    //     }
    // }
    //
    // fn testing_interior_mutability2() {
    //     unsafe {
    //         let mut data = UnsafeCell::new(10);
    //         let mref1 = &mut data;
    //         let sref2 = &*mref1;
    //         let ptr3 = sref2.get();
    //
    //         *ptr3 += 2;
    //         opaque_read(&*sref2.get());
    //         *sref2.get() += 3;
    //         *mref1.get() += 1;
    //
    //         println!("{}", *data.get());
    //     }
    // }
    //
    // fn testing_box() {
    //     unsafe {
    //         let mut data = Box::new(10);
    //         let ptr1 = (&mut *data) as *mut i32;
    //         *ptr1 += 1;
    //         *data += 10;
    //
    //         println!("{}", data);
    //     }
    // }
    //
    // testing_box();
}

// fn opaque_read(val: &i32) {
//     println!("{}", val);
// }
