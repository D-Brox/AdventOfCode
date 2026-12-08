// #![feature(int_roundings)]
use seq_macro::seq;

seq!( N in 01..=08 {

pub mod days {
    #(pub mod day~N;)*
}

});
