//! These commands check pipefail on the last pipeline of a closure whose output they collect.
//! The tests of `each` are in `each.rs`.

use nu_experimental::PIPE_FAIL;
use nu_test_support::prelude::*;
use rstest::rstest;

#[rstest]
#[case::chunk_by("[1] | chunk-by { fail | relay }")]
#[case::default_record("{a: null} | default { fail | relay } a")]
#[case::default_table("[{a: null}] | default { fail | relay } a")]
#[case::each_while("[1] | each while { fail | relay }")]
#[case::each_while_byte_stream("'a' | relay | each while { fail | relay }")]
#[case::generate("generate {|x| fail | lines | get -o 0 | default {out: 1} } 0")]
#[case::generate_with_input(
    "[1] | generate {|x, y| fail | lines | get -o 0 | default {out: 1} } 0"
)]
#[case::group_by("[1] | group-by { fail | relay }")]
#[case::insert_record("{a: 1} | insert b { fail | relay }")]
#[case::insert_table("[{a: 1}] | insert b { fail | relay }")]
#[case::insert_index("[1] | each {} | insert 1 { fail | relay }")]
#[case::items("{a: 1} | items {|k, v| fail | relay }")]
#[case::matrix_map("[[1 2]] | into matrix | matrix map { fail | lines | length }")]
#[case::matrix_reduce(
    "[[1 2]] | into matrix | matrix reduce --fold 0 {|it, acc| fail | lines | length }"
)]
#[case::metadata_set("1 | metadata set { fail | lines | get -o 0 | default {} }")]
#[case::par_each("[1] | par-each { fail | relay }")]
#[case::par_each_keep_order("[1] | par-each --keep-order { fail | relay }")]
#[case::par_each_single_value("1 | par-each { fail | relay }")]
#[case::record_apply("{a: 1} | record apply {a: { fail | relay }}")]
#[case::record_each("{a: 1} | record each { fail | lines | append [a b] }")]
#[case::record_walk("{a: 1} | record walk { fail | relay }")]
#[case::reduce("[1 2] | reduce {|it, acc| fail | relay }")]
#[case::rename("{a: 1} | rename --block { fail | relay }")]
#[case::sort_by("[2 1] | sort-by { fail | relay }")]
#[case::str_replace("'a' | str replace a { fail | relay }")]
#[case::str_replace_regex("'a' | str replace --regex a { fail | relay }")]
#[case::timeit("timeit { fail | relay }")]
#[case::uniq_by("[1 1] | uniq-by { fail | relay }")]
#[case::update_cells("[{a: 1}] | update cells { fail | relay }")]
#[case::update_record("{a: 1} | update a { fail | relay }")]
#[case::update_table("[{a: 1}] | update a { fail | relay }")]
#[case::upsert_record("{a: 1} | upsert a { fail | relay }")]
#[case::upsert_table("[{a: 1}] | upsert a { fail | relay }")]
#[case::upsert_index("[1] | each {} | upsert 0 { fail | relay }")]
#[nu_test_support::test]
#[exp(PIPE_FAIL)]
#[deps(TESTBIN_FAIL, TESTBIN_RELAY)]
fn stops_the_next_statement(#[case] code: &str) -> Result {
    test()
        .run(format!("{code}; 'continued'"))
        .expect_error_code_eq("nu::shell::non_zero_exit_code")
}

#[rstest]
#[case::insert("{a: 1} | insert b { do -i { fail | relay } }")]
#[case::par_each("[1] | par-each { do -i { fail | relay } }")]
#[case::reduce("[1 2] | reduce {|it, acc| do -i { fail | relay } }")]
#[nu_test_support::test]
#[exp(PIPE_FAIL)]
#[deps(TESTBIN_FAIL, TESTBIN_RELAY)]
fn do_ignore_errors_opts_out(#[case] code: &str) -> Result {
    test()
        .run(format!("{code}; 'continued'"))
        .expect_value_eq("continued")
}
