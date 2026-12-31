      * Given a reference saturation pressure, replay scalar, bulk,
      * statistics, registry and merge calls, including invalid rows.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BULK-CHECK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMBULK.
       COPY RMBULK REPLACING LEADING ==RM-== BY ==OTHER-==.
       COPY RMSUM REPLACING LEADING ==RM-== BY ==SUM-==.
       01 CMD PIC X(100).
       01 ST PIC X(40).
       01 SE PIC X(40).
       01 SV PIC X(40).
       01 VERSION-LEN USAGE BINARY-LONG.
       01 TI USAGE BINARY-DOUBLE UNSIGNED.
       01 T REDEFINES TI USAGE COMP-2.
       01 EI USAGE BINARY-DOUBLE UNSIGNED.
       01 EXPECTED REDEFINES EI USAGE COMP-2.
       01 PTR USAGE POINTER.
       01 VERSION-TEXT PIC X(80) BASED.
       01 FID USAGE BINARY-LONG.
       01 CNT USAGE BINARY-LONG.
       01 RC USAGE BINARY-LONG.
       01 NIN USAGE BINARY-DOUBLE UNSIGNED.
       01 NOUT USAGE BINARY-DOUBLE UNSIGNED.
       01 NROWS USAGE BINARY-DOUBLE UNSIGNED VALUE 3.
       01 INPUTS.
           05 INPUT-PTR USAGE POINTER.
       01 LENS.
           05 INPUT-LEN USAGE BINARY-DOUBLE UNSIGNED VALUE 3.
       01 OUTPUTS.
           05 OUTPUT-PTR USAGE POINTER.
       01 INPUT-VALUES.
           05 INPUT-V USAGE COMP-2 OCCURS 3.
       01 OUTPUT-VALUES.
           05 OUTPUT-V USAGE COMP-2 OCCURS 3.
       01 OUTPUT-BITS REDEFINES OUTPUT-VALUES.
           05 OUTPUT-I USAGE BINARY-DOUBLE UNSIGNED OCCURS 3.
       01 CODES.
           05 ROW-CODE USAGE BINARY-LONG OCCURS 3.
       PROCEDURE DIVISION.
           ACCEPT CMD FROM COMMAND-LINE
           UNSTRING CMD DELIMITED BY ALL SPACE INTO ST SE SV
           COMPUTE TI = FUNCTION NUMVAL(ST)
           COMPUTE EI = FUNCTION NUMVAL(SE)
           CALL STATIC "rm_steam_version" RETURNING PTR
           IF PTR = NULL PERFORM FAIL END-IF
           SET ADDRESS OF VERSION-TEXT TO PTR
           COMPUTE VERSION-LEN = FUNCTION LENGTH(FUNCTION TRIM(SV))
           IF VERSION-LEN = 0 PERFORM FAIL END-IF
           IF VERSION-TEXT (1:VERSION-LEN) NOT = SV (1:VERSION-LEN)
               PERFORM FAIL
           END-IF
           ADD 1 TO VERSION-LEN
           IF VERSION-TEXT (VERSION-LEN:1) NOT = X"00"
               PERFORM FAIL
           END-IF
           DISPLAY "checked version"
           CALL STATIC "rm_steam_function_count" RETURNING CNT
           IF CNT < 1 PERFORM FAIL END-IF
           CALL STATIC "rm_steam_function_id"
               USING BY REFERENCE Z"saturation_pressure" RETURNING FID
           IF FID < 0 OR FID >= CNT PERFORM FAIL END-IF
           CALL STATIC "rm_steam_function_shape"
               USING BY VALUE FID BY REFERENCE NIN NOUT RETURNING RC
           IF RC NOT = 0 OR NIN NOT = 1 OR NOUT NOT = 1
               PERFORM FAIL
           END-IF
           SET INPUT-PTR TO ADDRESS OF INPUT-VALUES
           SET OUTPUT-PTR TO ADDRESS OF OUTPUT-VALUES
           MOVE T TO INPUT-V (1) INPUT-V (2)
           MOVE -1 TO INPUT-V (3)
           CALL STATIC "rm_steam_call_batch"
               USING BY VALUE FID NROWS BY REFERENCE INPUTS LENS
               OUTPUTS CODES RETURNING RC
           PERFORM CHECK-ROWS
           INITIALIZE RM-BULK-STATS
           SET RM-LIMITS RM-BELOW RM-AT-OR-ABOVE RM-BIN-COUNTS
               RM-GROUP-IDS RM-GROUPS TO NULL
           MOVE LENGTH OF RM-BULK-STATS TO RM-BULK-SIZE
           MOVE 10 TO RM-FIRST-ROW
           CALL STATIC "rm_steam_call_batch_stats"
               USING BY VALUE FID NROWS BY REFERENCE INPUTS LENS
               OUTPUTS CODES RM-BULK-STATS RETURNING RC
           PERFORM CHECK-ROWS
           IF RM-COUNT NOT = 2 OR RM-FAILED NOT = 1
               OR RM-MEAN NOT = EXPECTED OR RM-VARIANCE NOT = 0
               OR RM-MIN NOT = EXPECTED OR RM-MAX NOT = EXPECTED
               OR RM-MIN-ROW NOT = 10 OR RM-MAX-ROW NOT = 10
               OR RM-HAS-MIN NOT = 1 OR RM-HAS-MAX NOT = 1
               PERFORM FAIL
           END-IF
           MOVE RM-BULK-STATS TO OTHER-BULK-STATS
           MOVE RM-BULK-SUMMARY TO SUM-SUMMARY
           CALL STATIC "rm_steam_summary_merge"
               USING BY REFERENCE SUM-SUMMARY RM-BULK-SUMMARY
               RETURNING RC
           IF RC NOT = 0 OR SUM-COUNT NOT = 4 OR SUM-FAILED NOT = 2
               OR SUM-MEAN NOT = EXPECTED OR SUM-VARIANCE NOT = 0
               PERFORM FAIL
           END-IF
           CALL STATIC "rm_steam_stats_merge"
               USING BY REFERENCE RM-BULK-STATS OTHER-BULK-STATS
               RETURNING RC
           IF RC NOT = 0 OR RM-COUNT NOT = 4 OR RM-FAILED NOT = 2
               OR RM-MEAN NOT = SUM-MEAN OR RM-VARIANCE NOT = 0
               PERFORM FAIL
           END-IF
      * Reject malformed sizes and mismatched shapes before writing.
           MOVE 0 TO OTHER-BULK-SIZE
           CALL STATIC "rm_steam_stats_merge"
               USING BY REFERENCE RM-BULK-STATS OTHER-BULK-STATS
               RETURNING RC
           IF RC NOT = -5 OR RM-COUNT NOT = 4 PERFORM FAIL END-IF
           MOVE 0 TO SUM-SIZE
           CALL STATIC "rm_steam_summary_merge"
               USING BY REFERENCE SUM-SUMMARY RM-BULK-SUMMARY
               RETURNING RC
           IF RC NOT = -5 PERFORM FAIL END-IF
           CALL STATIC "rm_steam_function_id"
               USING BY REFERENCE Z"unknown" RETURNING RC
           IF RC NOT = -4 PERFORM FAIL END-IF
           DISPLAY "checked malformed sizes"
           MOVE LENGTH OF OTHER-BULK-STATS TO OTHER-BULK-SIZE
           MOVE 1 TO OTHER-COLUMN
           CALL STATIC "rm_steam_stats_merge"
               USING BY REFERENCE RM-BULK-STATS OTHER-BULK-STATS
               RETURNING RC
           IF RC NOT = -5 OR RM-COUNT NOT = 4 PERFORM FAIL END-IF
           DISPLAY "checked shapes"
      * A null stats pointer preserves the ordinary batch values.
           CALL STATIC "rm_steam_call_batch_stats"
               USING BY VALUE FID NROWS BY REFERENCE INPUTS LENS
               OUTPUTS CODES BY VALUE 0 RETURNING RC
           PERFORM CHECK-ROWS
           DISPLAY "checked null stats"
      * Broadcast a single input to all rows.
           MOVE 1 TO INPUT-LEN
           CALL STATIC "rm_steam_call_batch"
               USING BY VALUE FID NROWS BY REFERENCE INPUTS LENS
               OUTPUTS CODES RETURNING RC
           IF RC NOT = 0 OR ROW-CODE (3) NOT = 0
               OR OUTPUT-I (3) NOT = EI PERFORM FAIL
           END-IF
           DISPLAY "checked broadcast"
      * Bad lengths and null input tables are call errors.
           MOVE 2 TO INPUT-LEN
           CALL STATIC "rm_steam_call_batch"
               USING BY VALUE FID NROWS BY REFERENCE INPUTS LENS
               OUTPUTS CODES RETURNING RC
           IF RC NOT = -3 OR OUTPUT-I (3) NOT = EI
               PERFORM FAIL
           END-IF
           MOVE 3 TO INPUT-LEN
           CALL STATIC "rm_steam_call_batch"
               USING BY VALUE FID NROWS BY VALUE 0 BY REFERENCE LENS
               OUTPUTS CODES RETURNING RC
           IF RC NOT = -2 PERFORM FAIL END-IF
           MOVE -1 TO FID
           CALL STATIC "rm_steam_function_shape"
               USING BY VALUE FID BY REFERENCE NIN NOUT RETURNING RC
           IF RC NOT = -1 PERFORM FAIL END-IF
           CALL STATIC "rm_steam_call_batch"
               USING BY VALUE FID NROWS BY REFERENCE INPUTS LENS
               OUTPUTS CODES RETURNING RC
           IF RC NOT = -1 PERFORM FAIL END-IF
           DISPLAY "COBOL bulk, registry, merges and version ok"
           STOP RUN.
       CHECK-ROWS.
           IF RC NOT = 0 OR ROW-CODE (1) NOT = 0
               OR ROW-CODE (2) NOT = 0 OR ROW-CODE (3) = 0
               OR OUTPUT-I (1) NOT = EI OR OUTPUT-I (2) NOT = EI
               PERFORM FAIL
           END-IF.
       FAIL.
           DISPLAY "COBOL bulk FAIL rc=" RC
           STOP RUN RETURNING 1.
