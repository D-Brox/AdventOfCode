use seq_macro::seq;

seq!( N in 01..=03 {

pub mod days {
    #(pub mod day~N;)*
}

});
