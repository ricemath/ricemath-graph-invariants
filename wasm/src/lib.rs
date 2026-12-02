//! Numbered WebAssembly calls over the C library. One instance per thread; a panic is a trap.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_calls_and_exact_high_word() {
        let mut out = vec![99]; let mut d = clear_detail();
        for (number, single, args) in [(38, false, vec![]), (15, false, vec![0; 32]), (15, true, vec![0; 33]), (10, false, vec![5, 497])] {
            assert_eq!(call(number, single, &args, &mut out, &mut d), 100);
            assert!(out.is_empty()); assert_eq!(d.code, 100); assert!(d.field.iter().all(|b| *b == 0)); assert_ne!(d.reason[0], 0);
        }
        assert_eq!(call(33, false, &[16], &mut out, &mut d), 0);
        assert_eq!(out, [0, 1 << 56]); assert_eq!(d.code, 0);
    }
    #[test]
    fn c_errors_are_forwarded() {
        let mut out = vec![99]; let mut d = clear_detail();
        let mut graph = vec![0; 33]; graph[0] = 33;
        let mut g = RmGraphinvGraph { n: 33, adjacency: [0; 32] }; let mut value = 0; let mut direct = clear_detail();
        // SAFETY: graph, output and detail are separate live values.
        assert_eq!(unsafe { rm_graphinv_diameter(&raw const g, &raw mut value, &raw mut direct) }, 257);
        assert_eq!(call(26, false, &graph, &mut out, &mut d), 257); assert_detail(&d, &direct); assert!(out.is_empty());
        g.n = 0; graph[0] = 0;
        // SAFETY: graph, output and detail are separate live values.
        assert_eq!(unsafe { rm_graphinv_diameter(&raw const g, &raw mut value, &raw mut direct) }, 2);
        assert_eq!(call(26, false, &graph, &mut out, &mut d), 2); assert_detail(&d, &direct);
        let mut integer = RmGraphinvU128 { lo: 0, hi: 0 };
        // SAFETY: output and detail are separate live values.
        assert_eq!(unsafe { rm_graphinv_labeled_graph_count(17, &raw mut integer, &raw mut direct) }, 257);
        assert_eq!(call(33, false, &[17], &mut out, &mut d), 257); assert_detail(&d, &direct);
        let g = graph_of(&ricemath_graph_invariants::Graph::petersen()); let mut values = [0.0; 32]; let mut count = 0;
        // SAFETY: separate live buffers hold at least the declared nine values.
        assert_eq!(unsafe { rm_graphinv_adjacency_spectrum(&raw const g, values.as_mut_ptr(), 9, &raw mut count, &raw mut direct) }, 513);
        let mut args = vec![g.n]; args.extend(g.adjacency); args.push(9);
        assert_eq!(call(11, false, &args, &mut out, &mut d), 513); assert_detail(&d, &direct);
    }
    fn assert_detail(a: &RmGraphinvErrorDetail, b: &RmGraphinvErrorDetail) {
        assert_eq!((a.code, a.set, a.expected, a.found, a.index, a.field, a.reason), (b.code, b.set, b.expected, b.found, b.index, b.field, b.reason));
        assert_eq!((a.expected_value.to_bits(), a.found_value.to_bits()), (b.expected_value.to_bits(), b.found_value.to_bits()));
    }
}
