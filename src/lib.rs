use seq_macro::seq;

seq!( N in 01..=04 {

pub mod days {
    #(pub mod day~N;)*
}

});
