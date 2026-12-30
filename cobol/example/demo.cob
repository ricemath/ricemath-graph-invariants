      *> Four towns in a ring, joined by four roads.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEMO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rm-const.cpy".
       COPY "rm-types.cpy".
       01 WS-ROADS BINARY-DOUBLE UNSIGNED OCCURS 8 TIMES.
       01 WS-N BINARY-DOUBLE UNSIGNED VALUE 4.
       01 WS-M BINARY-DOUBLE UNSIGNED VALUE 4.
       01 WS-LONG BINARY-DOUBLE UNSIGNED VALUE 40.
       01 WS-DIAMETER BINARY-DOUBLE UNSIGNED.
       01 WS-STATUS BINARY-LONG SIGNED.
       01 WS-KIND BINARY-LONG SIGNED.
       01 WS-LEN BINARY-LONG.
       01 WS-SHOW PIC Z(19)9.
       PROCEDURE DIVISION.
           MOVE 0 TO WS-ROADS(1) MOVE 1 TO WS-ROADS(2)
           MOVE 1 TO WS-ROADS(3) MOVE 2 TO WS-ROADS(4)
           MOVE 2 TO WS-ROADS(5) MOVE 3 TO WS-ROADS(6)
           MOVE 3 TO WS-ROADS(7) MOVE 0 TO WS-ROADS(8)
           CALL "rm_graphinv_graph_from_edges" USING
               BY VALUE WS-N BY REFERENCE WS-ROADS(1)
               BY VALUE WS-M BY REFERENCE RM-GRAPHINV-GRAPH
               RM-GRAPHINV-DETAIL RETURNING WS-STATUS
           IF WS-STATUS NOT = RM-GRAPHINV-OK
               DISPLAY "cannot build the graph" STOP RUN
           END-IF
           CALL "rm_graphinv_spanning_tree_count" USING
               BY REFERENCE RM-GRAPHINV-GRAPH RM-GRAPHINV-U128
               RM-GRAPHINV-DETAIL RETURNING WS-STATUS
           MOVE RM-U128-LO TO WS-SHOW
           DISPLAY "spanning trees: " FUNCTION TRIM(WS-SHOW)
           CALL "rm_graphinv_diameter" USING
               BY REFERENCE RM-GRAPHINV-GRAPH WS-DIAMETER
               RM-GRAPHINV-DETAIL RETURNING WS-STATUS
           MOVE WS-DIAMETER TO WS-SHOW
           DISPLAY "diameter: " FUNCTION TRIM(WS-SHOW)
      *> A graph may have at most 32 vertices.
           CALL "rm_graphinv_graph_path" USING
               BY VALUE WS-LONG BY REFERENCE RM-GRAPHINV-GRAPH
               RM-GRAPHINV-DETAIL RETURNING WS-STATUS
           IF WS-STATUS NOT = RM-GRAPHINV-OK
               CALL "rm_graphinv_error_kind" USING
                   BY VALUE WS-STATUS RETURNING WS-KIND
               MOVE 0 TO WS-LEN
               INSPECT RM-DETAIL-FIELD TALLYING WS-LEN FOR CHARACTERS
                   BEFORE INITIAL X"00"
               DISPLAY "error: kind " WS-KIND " in "
                   RM-DETAIL-FIELD(1:WS-LEN)
           END-IF
           STOP RUN.
