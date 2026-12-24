      *> Replays tests/fixtures/values.tsv (f64) and values_f32.tsv (f32)
      *> through the four spectrum functions, at the bound of each row.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SPECTRA.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TSV ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD TSV.
       01 TSV-ROW PIC X(30000).
       WORKING-STORAGE SECTION.
       COPY "rm-const.cpy".
       COPY "rm-types.cpy".
       01 WS-PATH PIC X(100).
       01 WS-PASS BINARY-LONG.
       01 WS-ROWS BINARY-LONG VALUE 0.
       01 WS-FAILS BINARY-LONG VALUE 0.
       01 WS-HEADER PIC 9.
       01 F-NAME PIC X(60).
       01 F-CASE PIC X(60).
       01 F-GRAPH PIC X(8000).
       01 F-INTS PIC X(60).
       01 F-ERR PIC X(60).
       01 F-WANT PIC X(16000).
       01 F-SCALE PIC X(60).
       01 F-K PIC X(60).
       01 WS-N BINARY-DOUBLE UNSIGNED.
       01 WS-EDGE-COUNT BINARY-DOUBLE UNSIGNED.
       01 WS-EDGES BINARY-DOUBLE UNSIGNED OCCURS 2048 TIMES.
       01 WS-P BINARY-LONG.
       01 WS-LEN BINARY-LONG.
       01 WS-RC BINARY-LONG SIGNED.
       01 WS-LIM BINARY-DOUBLE UNSIGNED.
       01 WS-COUNT BINARY-DOUBLE UNSIGNED.
       01 WS-I BINARY-LONG.
       01 WS-Y COMP-2 OCCURS 64 TIMES.
       01 WS-Z COMP-1 OCCURS 64 TIMES.
       01 WS-WANT COMP-2.
       01 WS-BOUND COMP-2.
       01 WS-EPS COMP-2.
       01 WS-SC COMP-2.
       01 WS-KK COMP-2.
       01 WS-DIFF COMP-2.
       01 WS-OK PIC 9.
       01 WS-POS BINARY-LONG.
       01 WS-END BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN.
           PERFORM VARYING WS-PASS FROM 1 BY 1 UNTIL WS-PASS > 2
               IF WS-PASS = 1
                   MOVE "../tests/fixtures/values.tsv" TO WS-PATH
                   MOVE 2.220446049250313E-16 TO WS-EPS
               ELSE
                   MOVE "../tests/fixtures/values_f32.tsv" TO WS-PATH
                   MOVE 1.1920928955078125E-07 TO WS-EPS
               END-IF
               PERFORM REPLAY-FILE
           END-PERFORM
           DISPLAY "spectra: rows " WS-ROWS " failed " WS-FAILS
           IF WS-FAILS > 0 OR WS-ROWS = 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       REPLAY-FILE.
           OPEN INPUT TSV
           MOVE 1 TO WS-HEADER
           PERFORM UNTIL 1 = 0
               READ TSV AT END EXIT PERFORM END-READ
               IF TSV-ROW(1:1) NOT = "#"
                   IF WS-HEADER = 1
                       MOVE 0 TO WS-HEADER
                   ELSE
                       MOVE SPACES TO F-NAME F-CASE F-GRAPH F-INTS
                           F-ERR F-WANT F-SCALE F-K
                       UNSTRING TSV-ROW DELIMITED BY X"09" INTO
                           F-NAME F-CASE F-GRAPH F-INTS F-ERR F-WANT
                           F-SCALE F-K
                       PERFORM RUN-ROW
                   END-IF
               END-IF
           END-PERFORM
           CLOSE TSV.

       RUN-ROW.
           MOVE 0 TO WS-N WS-EDGE-COUNT
           MOVE 0 TO WS-P
           INSPECT F-GRAPH TALLYING WS-P FOR CHARACTERS BEFORE INITIAL
               ":"
           COMPUTE WS-N = FUNCTION NUMVAL(F-GRAPH(1:WS-P))
           COMPUTE WS-P = WS-P + 2
           PERFORM UNTIL F-GRAPH(WS-P:1) = SPACE
               MOVE 0 TO WS-LEN
               INSPECT F-GRAPH(WS-P:) TALLYING WS-LEN FOR CHARACTERS
                   BEFORE INITIAL "-"
               ADD 1 TO WS-EDGE-COUNT
               COMPUTE WS-EDGES(2 * WS-EDGE-COUNT - 1) =
                   FUNCTION NUMVAL(F-GRAPH(WS-P:WS-LEN))
               COMPUTE WS-P = WS-P + WS-LEN + 1
               MOVE 0 TO WS-LEN
               INSPECT F-GRAPH(WS-P:) TALLYING WS-LEN FOR CHARACTERS
                   BEFORE INITIAL ","
               IF F-GRAPH(WS-P + WS-LEN:1) NOT = ","
                   MOVE 0 TO WS-LEN
                   INSPECT F-GRAPH(WS-P:) TALLYING WS-LEN FOR
                       CHARACTERS BEFORE INITIAL SPACE
               END-IF
               COMPUTE WS-EDGES(2 * WS-EDGE-COUNT) =
                   FUNCTION NUMVAL(F-GRAPH(WS-P:WS-LEN))
               COMPUTE WS-P = WS-P + WS-LEN + 1
           END-PERFORM
           CALL "rm_graphinv_graph_from_edges" USING
               BY VALUE WS-N BY REFERENCE WS-EDGES(1)
               BY VALUE WS-EDGE-COUNT
               BY REFERENCE RM-GRAPHINV-GRAPH RM-GRAPHINV-DETAIL
               RETURNING WS-RC
           IF WS-RC NOT = 0
               DISPLAY "cannot build graph of " F-CASE
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           COMPUTE WS-LIM = FUNCTION NUMVAL(F-INTS)
           MOVE 0 TO WS-COUNT
           PERFORM CALL-SPECTRUM
           ADD 1 TO WS-ROWS
           MOVE 0 TO WS-OK
           IF F-ERR(1:1) NOT = "-"
               IF WS-RC NOT = 0
                   MOVE 1 TO WS-OK
               END-IF
           ELSE
               IF WS-RC = 0
                   PERFORM COMPARE-LIST
               END-IF
           END-IF
           IF WS-OK = 0
               ADD 1 TO WS-FAILS
               DISPLAY "failed row: " FUNCTION TRIM(F-NAME) " "
                   FUNCTION TRIM(F-CASE)
           END-IF.

      *> Each value of the list o against the result, at k * scale * eps.
       COMPARE-LIST.
           MOVE 1 TO WS-OK
           COMPUTE WS-SC = FUNCTION NUMVAL-F(F-SCALE)
           COMPUTE WS-KK = FUNCTION NUMVAL-F(F-K)
           COMPUTE WS-BOUND = WS-KK * WS-SC * WS-EPS
           MOVE 1 TO WS-POS
           MOVE 0 TO WS-I
           PERFORM UNTIL WS-POS > 16000 OR F-WANT(WS-POS:1) = SPACE
               OR F-WANT(WS-POS:1) = "-" AND F-WANT(WS-POS + 1:1) =
               SPACE
               MOVE 0 TO WS-LEN
               INSPECT F-WANT(WS-POS:) TALLYING WS-LEN FOR CHARACTERS
                   BEFORE INITIAL ";"
               MOVE WS-LEN TO WS-END
               IF F-WANT(WS-POS + WS-LEN:1) NOT = ";"
                   MOVE 0 TO WS-END
                   INSPECT F-WANT(WS-POS:) TALLYING WS-END FOR
                       CHARACTERS BEFORE INITIAL SPACE
               END-IF
               COMPUTE WS-WANT = FUNCTION NUMVAL-F(
                   F-WANT(WS-POS:WS-END))
               ADD 1 TO WS-I
               IF WS-PASS = 1
                   COMPUTE WS-DIFF = WS-Y(WS-I) - WS-WANT
               ELSE
                   COMPUTE WS-DIFF = WS-Z(WS-I) - WS-WANT
               END-IF
               IF WS-DIFF < 0
                   COMPUTE WS-DIFF = 0 - WS-DIFF
               END-IF
               IF WS-DIFF > WS-BOUND
                   MOVE 0 TO WS-OK
               END-IF
               COMPUTE WS-POS = WS-POS + WS-END + 1
           END-PERFORM
           IF WS-I NOT = WS-COUNT
               MOVE 0 TO WS-OK
           END-IF.

       CALL-SPECTRUM.
           EVALUATE FUNCTION TRIM(F-NAME) ALSO WS-PASS
               WHEN "adjacency_spectrum" ALSO 1
                   CALL "rm_graphinv_adjacency_spectrum" USING
                       BY REFERENCE RM-GRAPHINV-GRAPH WS-Y(1)
                       BY VALUE WS-LIM BY REFERENCE WS-COUNT
                       RM-GRAPHINV-DETAIL RETURNING WS-RC
               WHEN "laplacian_spectrum" ALSO 1
                   CALL "rm_graphinv_laplacian_spectrum" USING
                       BY REFERENCE RM-GRAPHINV-GRAPH WS-Y(1)
                       BY VALUE WS-LIM BY REFERENCE WS-COUNT
                       RM-GRAPHINV-DETAIL RETURNING WS-RC
               WHEN "signless_laplacian_spectrum" ALSO 1
                   CALL "rm_graphinv_signless_laplacian_spectrum"
                       USING BY REFERENCE RM-GRAPHINV-GRAPH WS-Y(1)
                       BY VALUE WS-LIM BY REFERENCE WS-COUNT
                       RM-GRAPHINV-DETAIL RETURNING WS-RC
               WHEN "normalized_laplacian_spectrum" ALSO 1
                   CALL "rm_graphinv_normalized_laplacian_spectrum"
                       USING BY REFERENCE RM-GRAPHINV-GRAPH WS-Y(1)
                       BY VALUE WS-LIM BY REFERENCE WS-COUNT
                       RM-GRAPHINV-DETAIL RETURNING WS-RC
               WHEN "adjacency_spectrum" ALSO 2
                   CALL "rm_graphinv_adjacency_spectrum_f32" USING
                       BY REFERENCE RM-GRAPHINV-GRAPH WS-Z(1)
                       BY VALUE WS-LIM BY REFERENCE WS-COUNT
                       RM-GRAPHINV-DETAIL RETURNING WS-RC
               WHEN "laplacian_spectrum" ALSO 2
                   CALL "rm_graphinv_laplacian_spectrum_f32" USING
                       BY REFERENCE RM-GRAPHINV-GRAPH WS-Z(1)
                       BY VALUE WS-LIM BY REFERENCE WS-COUNT
                       RM-GRAPHINV-DETAIL RETURNING WS-RC
               WHEN "signless_laplacian_spectrum" ALSO 2
                   CALL
                     "rm_graphinv_signless_laplacian_spectrum_f32"
                       USING BY REFERENCE RM-GRAPHINV-GRAPH WS-Z(1)
                       BY VALUE WS-LIM BY REFERENCE WS-COUNT
                       RM-GRAPHINV-DETAIL RETURNING WS-RC
               WHEN OTHER
                   CALL
                     "rm_graphinv_normalized_laplacian_spectrum_f32"
                       USING BY REFERENCE RM-GRAPHINV-GRAPH WS-Z(1)
                       BY VALUE WS-LIM BY REFERENCE WS-COUNT
                       RM-GRAPHINV-DETAIL RETURNING WS-RC
           END-EVALUATE.
