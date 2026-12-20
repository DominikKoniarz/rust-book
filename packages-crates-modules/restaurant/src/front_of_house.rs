pub mod hosting;

fn test() {}

mod serving {
    fn test2() {}

    fn take_order() {}

    fn serve_order() {}

    fn take_payment() {}

    fn call_sth_from_hosting() {
        super::test();
        super::hosting::add_to_waitlist();
        test2();
    }
}
