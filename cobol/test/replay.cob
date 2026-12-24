      *> Replays the exact fixture rows of tests/fixtures/ and tests/data/
      *> through the C library (both ABI names), and checks the graph
      *> constructors against the graphs of the fixture cases.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TSV ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD TSV.
       01 TSV-ROW PIC X(30000).
       WORKING-STORAGE SECTION.
       COPY "rm-const.cpy".
       COPY "rm-types.cpy".
       01 WS-PATH PIC X(100).
       01 WS-FS PIC XX.
       01 WS-ROWS BINARY-LONG VALUE 0.
       01 WS-FAILS BINARY-LONG VALUE 0.
       01 WS-HEADER PIC 9 VALUE 1.
       01 F-NAME PIC X(60).
       01 F-CASE PIC X(60).
       01 F-GRAPH PIC X(8000).
       01 F-INTS PIC X(60).
       01 F-ERR PIC X(60).
       01 F-WANT PIC X(16000).
       01 WS-GOT PIC X(20000).
       01 WS-GOT-PTR BINARY-LONG.
       01 FN-NAME PIC X(100).
       01 FN-TMP PIC X(100).
       01 WS-ARG BINARY-DOUBLE UNSIGNED.
       01 WS-K BINARY-LONG UNSIGNED.
       01 WS-RC BINARY-LONG SIGNED.
       01 WS-KIND BINARY-LONG SIGNED.
       01 WS-OK PIC 9.
       01 WS-VARIANT PIC 9.
       01 WS-SKIP PIC 9.
       01 WS-N BINARY-DOUBLE UNSIGNED.
       01 WS-EDGE-COUNT BINARY-DOUBLE UNSIGNED.
       01 WS-EDGES BINARY-DOUBLE UNSIGNED OCCURS 2048 TIMES.
       01 WS-I BINARY-LONG.
       01 WS-J BINARY-LONG.
       01 WS-P BINARY-LONG.
       01 WS-Q BINARY-LONG.
       01 WS-LEN BINARY-LONG.
       01 WS-TXT PIC X(40).
       01 WS-NUM PIC -(38)9.
       01 WS-BIG PIC S9(38).
       01 WS-U64 BINARY-DOUBLE UNSIGNED.
       01 WS-U32 BINARY-LONG UNSIGNED.
       01 WS-I32 BINARY-LONG SIGNED.
       01 WS-SZ BINARY-DOUBLE UNSIGNED.
       01 WS-COUNT BINARY-DOUBLE UNSIGNED.
       01 WS-PAIRS BINARY-DOUBLE UNSIGNED OCCURS 64 TIMES.
       01 WS-BIT BINARY-DOUBLE UNSIGNED.
       01 WS-A BINARY-DOUBLE UNSIGNED.
       01 WS-PASS BINARY-LONG.
       01 WS-GOT-PIC.
           05 FILLER PIC X.
       01 WS-GRAPH2.
           05 G2-N USAGE BINARY-LONG UNSIGNED.
           05 G2-ADJ USAGE BINARY-LONG UNSIGNED OCCURS 32 TIMES.
       01 WS-B PIC X(40).
       01 WS-NN BINARY-DOUBLE UNSIGNED.
       PROCEDURE DIVISION.
       MAIN.
           PERFORM VARYING WS-PASS FROM 1 BY 1 UNTIL WS-PASS > 11
               EVALUATE WS-PASS
                   WHEN 1 MOVE "../tests/fixtures/exact.tsv" TO WS-PATH
                   WHEN 2 MOVE "../tests/data/charpoly_more.tsv"
                       TO WS-PATH
                   WHEN 3 MOVE "../tests/data/charpoly_seidel.tsv"
                       TO WS-PATH
                   WHEN 4 MOVE "../tests/data/chromatic_more.tsv"
                       TO WS-PATH
                   WHEN 5 MOVE "../tests/data/domination.tsv" TO WS-PATH
                   WHEN 6 MOVE "../tests/data/families_euler.tsv"
                       TO WS-PATH
                   WHEN 7 MOVE "../tests/data/families_more.tsv"
                       TO WS-PATH
                   WHEN 8 MOVE "../tests/data/matching_more.tsv"
                       TO WS-PATH
                   WHEN 9 MOVE "../tests/data/metric_more.tsv"
                       TO WS-PATH
                   WHEN 10 MOVE "../tests/data/tutte_more.tsv"
                       TO WS-PATH
                   WHEN OTHER MOVE "../tests/fixtures/exact.tsv"
                       TO WS-PATH
               END-EVALUATE
               IF WS-PASS < 11
                   PERFORM REPLAY-FILE
               ELSE
                   IF WS-PASS = 11
                       PERFORM CONSTRUCTOR-FILE
                   END-IF
               END-IF
           END-PERFORM
           DISPLAY "replay: rows " WS-ROWS " failed " WS-FAILS
           IF WS-FAILS > 0 OR WS-ROWS = 0
               DISPLAY "replay failed"
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       REPLAY-FILE.
           OPEN INPUT TSV
           IF WS-FS NOT = "00"
               DISPLAY "cannot open " WS-PATH
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           MOVE 0 TO WS-HEADER
           IF WS-PASS = 1
               MOVE 1 TO WS-HEADER
           END-IF
           PERFORM UNTIL 1 = 0
               READ TSV AT END EXIT PERFORM END-READ
               IF TSV-ROW(1:1) = "#"
                   CONTINUE
               ELSE
                   IF WS-HEADER = 1
                       MOVE 0 TO WS-HEADER
                   ELSE
                       PERFORM SPLIT-ROW
                       PERFORM RUN-ROW
                   END-IF
               END-IF
           END-PERFORM
           CLOSE TSV.

      *> The data files have no header row except exact.tsv; a data
      *> file starts with a data row, so its first row is run too.
       SPLIT-ROW.
           MOVE SPACES TO F-NAME F-CASE F-GRAPH F-INTS F-ERR F-WANT
           UNSTRING TSV-ROW DELIMITED BY X"09" INTO
               F-NAME F-CASE F-GRAPH F-INTS F-ERR F-WANT.

       RUN-ROW.
      *> The data files separate a list with "," and exact.tsv with ";".
           IF FUNCTION TRIM(F-NAME) NOT = "line_graph"
               INSPECT F-WANT REPLACING ALL "," BY ";"
           END-IF
           PERFORM BUILD-GRAPH
           PERFORM VARYING WS-VARIANT FROM 0 BY 1 UNTIL WS-VARIANT > 1
               MOVE SPACES TO FN-NAME
               IF WS-VARIANT = 0
                   MOVE FUNCTION TRIM(F-NAME) TO FN-NAME
               ELSE
                   STRING FUNCTION TRIM(F-NAME) "_f32"
                       DELIMITED BY SIZE INTO FN-NAME
               END-IF
               PERFORM CALL-FUNCTION
               IF WS-SKIP = 0
                   PERFORM CHECK-ROW
               END-IF
           END-PERFORM.

      *> Builds RM-GRAPHINV-GRAPH from "n:u-v,u-v" ("-" and "" no graph).
       BUILD-GRAPH.
           MOVE 0 TO WS-N WS-EDGE-COUNT
           MOVE 0 TO WS-P
           INSPECT F-GRAPH TALLYING WS-P FOR CHARACTERS BEFORE INITIAL
               ":"
           IF F-GRAPH(1:1) NOT = "-" AND F-GRAPH(1:1) NOT = SPACE
               COMPUTE WS-N = FUNCTION NUMVAL(F-GRAPH(1:WS-P))
               COMPUTE WS-P = WS-P + 2
               PERFORM UNTIL F-GRAPH(WS-P:1) = SPACE OR
                             F-GRAPH(WS-P:1) = "-"
                   MOVE 0 TO WS-LEN
                   INSPECT F-GRAPH(WS-P:) TALLYING WS-LEN FOR
                       CHARACTERS BEFORE INITIAL "-"
                   ADD 1 TO WS-EDGE-COUNT
                   COMPUTE WS-EDGES(2 * WS-EDGE-COUNT - 1) =
                       FUNCTION NUMVAL(F-GRAPH(WS-P:WS-LEN))
                   COMPUTE WS-P = WS-P + WS-LEN + 1
                   MOVE 0 TO WS-LEN
                   INSPECT F-GRAPH(WS-P:) TALLYING WS-LEN FOR
                       CHARACTERS BEFORE INITIAL ","
                   IF F-GRAPH(WS-P + WS-LEN:1) NOT = ","
                       MOVE 0 TO WS-LEN
                       INSPECT F-GRAPH(WS-P:) TALLYING WS-LEN FOR
                           CHARACTERS BEFORE INITIAL SPACE
                   END-IF
                   COMPUTE WS-EDGES(2 * WS-EDGE-COUNT) =
                       FUNCTION NUMVAL(F-GRAPH(WS-P:WS-LEN))
                   COMPUTE WS-P = WS-P + WS-LEN + 1
               END-PERFORM
           END-IF
           CALL "rm_graphinv_graph_from_edges" USING
               BY VALUE WS-N BY REFERENCE WS-EDGES(1)
               BY VALUE WS-EDGE-COUNT
               BY REFERENCE RM-GRAPHINV-GRAPH RM-GRAPHINV-DETAIL
               RETURNING WS-RC
           IF WS-RC NOT = 0
               DISPLAY "cannot build graph of " F-CASE
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF.

      *> Calls the function named FN-NAME (no prefix) by its output kind;
      *> sets WS-RC, WS-GOT and WS-SKIP (1: the name has no such function).
       CALL-FUNCTION.
           MOVE 0 TO WS-SKIP
           MOVE SPACES TO WS-GOT
           MOVE 1 TO WS-GOT-PTR
           MOVE 0 TO WS-ARG WS-SZ WS-U64 WS-U32 WS-I32
           MOVE LOW-VALUES TO RM-GRAPHINV-U128 RM-GRAPHINV-POLY
           MOVE LOW-VALUES TO RM-GRAPHINV-DETAIL
           IF F-INTS(1:1) NOT = "-" AND F-INTS(1:1) NOT = SPACE
               COMPUTE WS-ARG = FUNCTION NUMVAL(F-INTS)
           END-IF
           MOVE WS-ARG TO WS-K
           MOVE 64 TO WS-A
           EVALUATE FUNCTION TRIM(FN-NAME)
           WHEN "characteristic_polynomial"
               CALL "rm_graphinv_characteristic_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "laplacian_characteristic_polynomial"
               CALL "rm_graphinv_laplacian_characteristic_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "chromatic_polynomial"
               CALL "rm_graphinv_chromatic_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "matching_polynomial"
               CALL "rm_graphinv_matching_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "independence_polynomial"
               CALL "rm_graphinv_independence_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "clique_polynomial"
               CALL "rm_graphinv_clique_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "tutte_polynomial"
               CALL "rm_graphinv_tutte_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-TUTTE RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-TUTTE
           WHEN "chromatic_number"
               CALL "rm_graphinv_chromatic_number" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "independence_number"
               CALL "rm_graphinv_independence_number" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "clique_number"
               CALL "rm_graphinv_clique_number" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "component_count"
               CALL "rm_graphinv_component_count" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "diameter"
               CALL "rm_graphinv_diameter" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "radius"
               CALL "rm_graphinv_radius" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "girth"
               CALL "rm_graphinv_girth" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "triangle_count"
               CALL "rm_graphinv_triangle_count" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U64 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U64
           WHEN "wiener_index"
               CALL "rm_graphinv_wiener_index" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U64 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U64
           WHEN "perfect_matching_count"
               CALL "rm_graphinv_perfect_matching_count" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "spanning_tree_count"
               CALL "rm_graphinv_spanning_tree_count" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "labeled_graph_count"
               CALL "rm_graphinv_labeled_graph_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "connected_labeled_graph_count"
               CALL "rm_graphinv_connected_labeled_graph_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "labeled_tree_count"
               CALL "rm_graphinv_labeled_tree_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "unlabeled_graph_count"
               CALL "rm_graphinv_unlabeled_graph_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "unlabeled_tree_count"
               CALL "rm_graphinv_unlabeled_tree_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "signless_laplacian_characteristic_polynomial"
               CALL "rm_graphinv_signless_laplacian_characteristic_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "distance_characteristic_polynomial"
               CALL "rm_graphinv_distance_characteristic_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "seidel_characteristic_polynomial"
               CALL "rm_graphinv_seidel_characteristic_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "line_graph"
               CALL "rm_graphinv_line_graph" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-GRAPH2 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-GRAPH
           WHEN "line_graph_f32"
               CALL "rm_graphinv_line_graph_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-GRAPH2 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-GRAPH
           WHEN "chromatic_index"
               CALL "rm_graphinv_chromatic_index" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "chromatic_index_f32"
               CALL "rm_graphinv_chromatic_index_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "acyclic_orientation_count"
               CALL "rm_graphinv_acyclic_orientation_count" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "acyclic_orientation_count_f32"
               CALL "rm_graphinv_acyclic_orientation_count_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "labeled_rooted_tree_count"
               CALL "rm_graphinv_labeled_rooted_tree_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "labeled_rooted_tree_count_f32"
               CALL "rm_graphinv_labeled_rooted_tree_count_f32" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "labeled_forest_count"
               CALL "rm_graphinv_labeled_forest_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "labeled_forest_count_f32"
               CALL "rm_graphinv_labeled_forest_count_f32" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "unlabeled_rooted_tree_count"
               CALL "rm_graphinv_unlabeled_rooted_tree_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "unlabeled_rooted_tree_count_f32"
               CALL "rm_graphinv_unlabeled_rooted_tree_count_f32" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "unlabeled_connected_graph_count"
               CALL "rm_graphinv_unlabeled_connected_graph_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "unlabeled_connected_graph_count_f32"
               CALL "rm_graphinv_unlabeled_connected_graph_count_f32" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "unlabeled_forest_count"
               CALL "rm_graphinv_unlabeled_forest_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "unlabeled_forest_count_f32"
               CALL "rm_graphinv_unlabeled_forest_count_f32" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "labeled_even_graph_count"
               CALL "rm_graphinv_labeled_even_graph_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "labeled_even_graph_count_f32"
               CALL "rm_graphinv_labeled_even_graph_count_f32" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "labeled_bicoloured_graph_count"
               CALL "rm_graphinv_labeled_bicoloured_graph_count" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "labeled_bicoloured_graph_count_f32"
               CALL "rm_graphinv_labeled_bicoloured_graph_count_f32" USING
                   BY VALUE WS-ARG BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "domination_polynomial"
               CALL "rm_graphinv_domination_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "domination_polynomial_f32"
               CALL "rm_graphinv_domination_polynomial_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "domination_number"
               CALL "rm_graphinv_domination_number" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "domination_number_f32"
               CALL "rm_graphinv_domination_number_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "independent_domination_number"
               CALL "rm_graphinv_independent_domination_number" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "independent_domination_number_f32"
               CALL "rm_graphinv_independent_domination_number_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "vertex_cover_number"
               CALL "rm_graphinv_vertex_cover_number" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "vertex_cover_number_f32"
               CALL "rm_graphinv_vertex_cover_number_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "matching_number"
               CALL "rm_graphinv_matching_number" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "matching_number_f32"
               CALL "rm_graphinv_matching_number_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "hosoya_index"
               CALL "rm_graphinv_hosoya_index" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "hosoya_index_f32"
               CALL "rm_graphinv_hosoya_index_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "edge_cover_number"
               CALL "rm_graphinv_edge_cover_number" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "edge_cover_number_f32"
               CALL "rm_graphinv_edge_cover_number_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "center"
               CALL "rm_graphinv_center" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U32 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-U32 TO WS-U64
               PERFORM PUT-U64
           WHEN "center_f32"
               CALL "rm_graphinv_center_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U32 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-U32 TO WS-U64
               PERFORM PUT-U64
           WHEN "periphery"
               CALL "rm_graphinv_periphery" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U32 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-U32 TO WS-U64
               PERFORM PUT-U64
           WHEN "periphery_f32"
               CALL "rm_graphinv_periphery_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U32 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-U32 TO WS-U64
               PERFORM PUT-U64
           WHEN "is_bipartite"
               CALL "rm_graphinv_is_bipartite" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-I32 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-I32 TO WS-U64
               PERFORM PUT-U64
           WHEN "is_bipartite_f32"
               CALL "rm_graphinv_is_bipartite_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-I32 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-I32 TO WS-U64
               PERFORM PUT-U64
           WHEN "odd_girth"
               CALL "rm_graphinv_odd_girth" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "odd_girth_f32"
               CALL "rm_graphinv_odd_girth_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "hyper_wiener_index"
               CALL "rm_graphinv_hyper_wiener_index" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U64 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U64
           WHEN "hyper_wiener_index_f32"
               CALL "rm_graphinv_hyper_wiener_index_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U64 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U64
           WHEN "degree_distance"
               CALL "rm_graphinv_degree_distance" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U64 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U64
           WHEN "degree_distance_f32"
               CALL "rm_graphinv_degree_distance_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U64 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U64
           WHEN "gutman_index"
               CALL "rm_graphinv_gutman_index" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U64 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U64
           WHEN "gutman_index_f32"
               CALL "rm_graphinv_gutman_index_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE WS-U64 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U64
           WHEN "flow_polynomial"
               CALL "rm_graphinv_flow_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "flow_polynomial_f32"
               CALL "rm_graphinv_flow_polynomial_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "reliability_polynomial"
               CALL "rm_graphinv_reliability_polynomial" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "reliability_polynomial_f32"
               CALL "rm_graphinv_reliability_polynomial_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY REFERENCE RM-GRAPHINV-POLY RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-POLY
           WHEN "eccentricity"
               CALL "rm_graphinv_eccentricity" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY VALUE WS-ARG BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "maximum_matching"
               CALL "rm_graphinv_maximum_matching" USING BY REFERENCE RM-GRAPHINV-GRAPH
                   WS-PAIRS(1) BY VALUE WS-A
                   BY REFERENCE WS-COUNT RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-COUNT TO WS-U64
               PERFORM PUT-U64
           WHEN "eccentricity_f32"
               CALL "rm_graphinv_eccentricity_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY VALUE WS-ARG BY REFERENCE WS-SZ RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-SZ TO WS-U64
               PERFORM PUT-U64
           WHEN "maximum_matching_f32"
               CALL "rm_graphinv_maximum_matching_f32" USING BY REFERENCE RM-GRAPHINV-GRAPH
                   WS-PAIRS(1) BY VALUE WS-A
                   BY REFERENCE WS-COUNT RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               MOVE WS-COUNT TO WS-U64
               PERFORM PUT-U64
           WHEN "proper_colouring_count"
               CALL "rm_graphinv_proper_colouring_count" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY VALUE WS-K BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "proper_colouring_count_f32"
               CALL "rm_graphinv_proper_colouring_count_f32" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY VALUE WS-K BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "walk_count"
               CALL "rm_graphinv_walk_count" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY VALUE WS-K BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
           WHEN "closed_walk_count"
               CALL "rm_graphinv_closed_walk_count" USING
                   BY REFERENCE RM-GRAPHINV-GRAPH BY VALUE WS-K BY REFERENCE RM-GRAPHINV-U128 RM-GRAPHINV-DETAIL
                   RETURNING WS-RC
               PERFORM PUT-U128
               WHEN OTHER
                   MOVE 1 TO WS-SKIP
           END-EVALUATE
           IF WS-SKIP = 1 AND WS-VARIANT = 0
               DISPLAY "no function " FUNCTION TRIM(F-NAME)
               ADD 1 TO WS-FAILS
           END-IF.

       PUT-U64.
           MOVE WS-U64 TO WS-NUM
           STRING FUNCTION TRIM(WS-NUM) DELIMITED BY SIZE
               INTO WS-GOT WITH POINTER WS-GOT-PTR.

       PUT-U128.
           PERFORM U128-TEXT
           STRING FUNCTION TRIM(WS-NUM) DELIMITED BY SIZE
               INTO WS-GOT WITH POINTER WS-GOT-PTR.

       U128-TEXT.
           COMPUTE WS-BIG = RM-U128-HI * 18446744073709551616
               + RM-U128-LO
               ON SIZE ERROR ADD 1 TO WS-FAILS
           END-COMPUTE
           MOVE WS-BIG TO WS-NUM.

       PUT-POLY.
           PERFORM VARYING WS-I FROM 1 BY 1
               UNTIL WS-I > RM-POLY-DEGREE + 1
               COMPUTE WS-BIG = RM-POLY-HI(WS-I) * 18446744073709551616
                   + RM-POLY-LO(WS-I)
                   ON SIZE ERROR ADD 1 TO WS-FAILS
               END-COMPUTE
               MOVE WS-BIG TO WS-NUM
               IF WS-I > 1
                   STRING ";" DELIMITED BY SIZE INTO WS-GOT
                       WITH POINTER WS-GOT-PTR
               END-IF
               STRING FUNCTION TRIM(WS-NUM) DELIMITED BY SIZE
                   INTO WS-GOT WITH POINTER WS-GOT-PTR
           END-PERFORM.

       PUT-TUTTE.
           MOVE RM-TUTTE-X TO WS-NUM
           STRING FUNCTION TRIM(WS-NUM) ";" DELIMITED BY SIZE
               INTO WS-GOT WITH POINTER WS-GOT-PTR
           MOVE RM-TUTTE-Y TO WS-NUM
           STRING FUNCTION TRIM(WS-NUM) DELIMITED BY SIZE
               INTO WS-GOT WITH POINTER WS-GOT-PTR
           PERFORM VARYING WS-I FROM 0 BY 1 UNTIL WS-I > RM-TUTTE-X
               PERFORM VARYING WS-J FROM 0 BY 1 UNTIL WS-J > RM-TUTTE-Y
                   MOVE RM-TUTTE-COEFF(WS-I * RM-GRAPHINV-TUTTE-LEN
                       + WS-J + 1) TO WS-NUM
                   STRING ";" FUNCTION TRIM(WS-NUM) DELIMITED BY SIZE
                       INTO WS-GOT WITH POINTER WS-GOT-PTR
               END-PERFORM
           END-PERFORM.

      *> Text "n:u-v,u-v" of WS-GRAPH2 (the edges u < v, in order).
       PUT-GRAPH.
           MOVE G2-N TO WS-NUM
           STRING FUNCTION TRIM(WS-NUM) ":" DELIMITED BY SIZE
               INTO WS-GOT WITH POINTER WS-GOT-PTR
           MOVE 0 TO WS-Q
           PERFORM VARYING WS-I FROM 0 BY 1 UNTIL WS-I >= G2-N
               PERFORM VARYING WS-J FROM WS-I BY 1 UNTIL WS-J >= G2-N
                   IF WS-J > WS-I
                       COMPUTE WS-BIT = FUNCTION MOD(
                           FUNCTION INTEGER(G2-ADJ(WS-I + 1)
                               / (2 ** WS-J)), 2)
                       IF WS-BIT = 1
                           IF WS-Q = 1
                               STRING "," DELIMITED BY SIZE INTO WS-GOT
                                   WITH POINTER WS-GOT-PTR
                           END-IF
                           MOVE 1 TO WS-Q
                           MOVE WS-I TO WS-NUM
                           STRING FUNCTION TRIM(WS-NUM) "-"
                               DELIMITED BY SIZE INTO WS-GOT
                               WITH POINTER WS-GOT-PTR
                           MOVE WS-J TO WS-NUM
                           STRING FUNCTION TRIM(WS-NUM)
                               DELIMITED BY SIZE INTO WS-GOT
                               WITH POINTER WS-GOT-PTR
                       END-IF
                   END-IF
               END-PERFORM
           END-PERFORM.

       CHECK-ROW.
           ADD 1 TO WS-ROWS
           MOVE 0 TO WS-OK
           CALL "rm_graphinv_error_kind" USING BY VALUE WS-RC
               RETURNING WS-KIND
           EVALUATE TRUE
               WHEN F-ERR(1:1) = "-"
                   IF WS-RC = 0 AND
                      FUNCTION TRIM(WS-GOT) = FUNCTION TRIM(F-WANT)
                       MOVE 1 TO WS-OK
                   END-IF
               WHEN F-ERR(1:7) = "NoValue"
                   IF WS-KIND = RM-GRAPHINV-NO-VALUE
                       MOVE 1 TO WS-OK
                   END-IF
               WHEN OTHER
                   MOVE 0 TO WS-LEN
                   INSPECT RM-DETAIL-FIELD TALLYING WS-LEN FOR
                       CHARACTERS BEFORE INITIAL X"00"
                   MOVE SPACES TO WS-B
                   STRING "InvalidInput:" RM-DETAIL-FIELD(1:WS-LEN)
                       DELIMITED BY SIZE INTO WS-B
                   IF WS-KIND = RM-GRAPHINV-INVALID-INPUT AND
                      FUNCTION TRIM(WS-B) = FUNCTION TRIM(F-ERR)
                       MOVE 1 TO WS-OK
                   END-IF
           END-EVALUATE
           IF WS-OK = 0
               ADD 1 TO WS-FAILS
               DISPLAY "failed row: " FUNCTION TRIM(F-NAME) " "
                   FUNCTION TRIM(F-CASE) " rc " WS-RC
               DISPLAY "  got " FUNCTION TRIM(WS-GOT(1:200))
               DISPLAY "  want " FUNCTION TRIM(F-WANT(1:200))
           END-IF.

      *> The graph constructors against the graph of each fixture case.
       CONSTRUCTOR-FILE.
           OPEN INPUT TSV
           PERFORM UNTIL 1 = 0
               READ TSV AT END EXIT PERFORM END-READ
               IF TSV-ROW(1:1) NOT = "#"
                   PERFORM SPLIT-ROW
                   IF FUNCTION TRIM(F-NAME) = "component_count"
                       PERFORM CHECK-CONSTRUCTOR
                   END-IF
               END-IF
           END-PERFORM
           CLOSE TSV.

       CHECK-CONSTRUCTOR.
           MOVE 1 TO WS-SKIP
           MOVE SPACES TO FN-NAME
           MOVE 0 TO WS-N WS-NN
           EVALUATE FUNCTION TRIM(F-CASE)
               WHEN "empty3" MOVE "empty" TO FN-NAME
                   MOVE 3 TO WS-N
               WHEN "c3" WHEN "c4" WHEN "c5" WHEN "c6" WHEN "c8"
               WHEN "c12" WHEN "c32"
                   MOVE "cycle" TO FN-NAME
                   COMPUTE WS-N = FUNCTION NUMVAL(F-CASE(2:))
               WHEN "k2" WHEN "k3" WHEN "k4" WHEN "k5" WHEN "k6"
               WHEN "k8" WHEN "k10" WHEN "k16"
                   MOVE "complete" TO FN-NAME
                   COMPUTE WS-N = FUNCTION NUMVAL(F-CASE(2:))
               WHEN "p3" WHEN "p4" WHEN "p6" WHEN "p10" WHEN "p20"
               WHEN "p32"
                   MOVE "path" TO FN-NAME
                   COMPUTE WS-N = FUNCTION NUMVAL(F-CASE(2:))
               WHEN "q3" WHEN "q4" WHEN "q5"
                   MOVE "hypercube" TO FN-NAME
                   COMPUTE WS-N = FUNCTION NUMVAL(F-CASE(2:))
               WHEN "star6"
                   MOVE "star" TO FN-NAME
                   MOVE 6 TO WS-N
               WHEN "wheel6" WHEN "wheel8"
                   MOVE "wheel" TO FN-NAME
                   COMPUTE WS-N = FUNCTION NUMVAL(F-CASE(6:))
               WHEN "petersen"
                   MOVE "petersen" TO FN-NAME
               WHEN "grid33" MOVE "grid" TO FN-NAME
                   MOVE 3 TO WS-N WS-NN
               WHEN "grid44" MOVE "grid" TO FN-NAME
                   MOVE 4 TO WS-N WS-NN
               WHEN "k23" WHEN "k33" WHEN "k34" WHEN "k1616"
                   MOVE "complete_bipartite" TO FN-NAME
                   EVALUATE FUNCTION TRIM(F-CASE)
                       WHEN "k23" MOVE 2 TO WS-N MOVE 3 TO WS-NN
                       WHEN "k33" MOVE 3 TO WS-N MOVE 3 TO WS-NN
                       WHEN "k34" MOVE 3 TO WS-N MOVE 4 TO WS-NN
                       WHEN OTHER MOVE 16 TO WS-N MOVE 16 TO WS-NN
                   END-EVALUATE
           END-EVALUATE
           IF FN-NAME NOT = SPACES
               MOVE 0 TO WS-SKIP
               EVALUATE FUNCTION TRIM(FN-NAME)
                   WHEN "petersen"
                       CALL "rm_graphinv_graph_petersen" USING
                           BY REFERENCE WS-GRAPH2 RM-GRAPHINV-DETAIL
                           RETURNING WS-RC
                   WHEN "grid"
                       CALL "rm_graphinv_graph_grid" USING
                           BY VALUE WS-N WS-NN
                           BY REFERENCE WS-GRAPH2 RM-GRAPHINV-DETAIL
                           RETURNING WS-RC
                   WHEN "complete_bipartite"
                       CALL "rm_graphinv_graph_complete_bipartite"
                           USING BY VALUE WS-N WS-NN
                           BY REFERENCE WS-GRAPH2 RM-GRAPHINV-DETAIL
                           RETURNING WS-RC
                   WHEN "empty"
                       CALL "rm_graphinv_graph_empty" USING
                           BY VALUE WS-N BY REFERENCE
                           WS-GRAPH2 RM-GRAPHINV-DETAIL
                           RETURNING WS-RC
                   WHEN "path"
                       CALL "rm_graphinv_graph_path" USING
                           BY VALUE WS-N BY REFERENCE
                           WS-GRAPH2 RM-GRAPHINV-DETAIL
                           RETURNING WS-RC
                   WHEN "cycle"
                       CALL "rm_graphinv_graph_cycle" USING
                           BY VALUE WS-N BY REFERENCE
                           WS-GRAPH2 RM-GRAPHINV-DETAIL
                           RETURNING WS-RC
                   WHEN "complete"
                       CALL "rm_graphinv_graph_complete" USING
                           BY VALUE WS-N BY REFERENCE
                           WS-GRAPH2 RM-GRAPHINV-DETAIL
                           RETURNING WS-RC
                   WHEN "star"
                       CALL "rm_graphinv_graph_star" USING
                           BY VALUE WS-N BY REFERENCE
                           WS-GRAPH2 RM-GRAPHINV-DETAIL
                           RETURNING WS-RC
                   WHEN "wheel"
                       CALL "rm_graphinv_graph_wheel" USING
                           BY VALUE WS-N BY REFERENCE
                           WS-GRAPH2 RM-GRAPHINV-DETAIL
                           RETURNING WS-RC
                   WHEN "hypercube"
                       CALL "rm_graphinv_graph_hypercube" USING
                           BY VALUE WS-N BY REFERENCE
                           WS-GRAPH2 RM-GRAPHINV-DETAIL
                           RETURNING WS-RC
               END-EVALUATE
               MOVE SPACES TO WS-GOT
               MOVE 1 TO WS-GOT-PTR
               PERFORM PUT-GRAPH
               ADD 1 TO WS-ROWS
               IF WS-RC NOT = 0 OR
                  FUNCTION TRIM(WS-GOT) NOT = FUNCTION TRIM(F-GRAPH)
                   ADD 1 TO WS-FAILS
                   DISPLAY "failed constructor: " FUNCTION TRIM(F-CASE)
                   DISPLAY FUNCTION TRIM(WS-GOT(1:90))
               END-IF
           END-IF.
