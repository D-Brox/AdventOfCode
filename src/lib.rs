use seq_macro::seq;

seq!( N in 01..=25 {

pub mod days {
    #(pub mod day~N;)*
}

});
