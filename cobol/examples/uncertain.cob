      * Plain call and uncertain (-U) call, the note field and the
      * reference table. Command line: path of uncertain_reference.tsv.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REF ASSIGN TO REFPATH
               ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD  REF.
       01  REF-LINE PIC X(400).
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       COPY RMUNCRT.
       01 REFPATH PIC X(200).
       01 EOF-FLAG PIC X VALUE "N".
       01 FNAME PIC X(40).
       01 SINP PIC X(40).
       01 SIDX PIC X(10).
       01 SVAL PIC X(40).
       01 SGRAD PIC X(40).
       01 RC USAGE BINARY-LONG.
       01 PLAIN USAGE COMP-2.
       01 PLAIN-BITS REDEFINES PLAIN USAGE BINARY-DOUBLE UNSIGNED.
       01 UVAL USAGE COMP-2.
       01 UVAL-BITS REDEFINES UVAL USAGE BINARY-DOUBLE UNSIGNED.
       01 REFV USAGE COMP-2.
       01 REFG USAGE COMP-2.
       01 ABSG USAGE COMP-2.
       01 DIFF USAGE COMP-2.
       01 TOL USAGE COMP-2.
       01 ROWS USAGE BINARY-LONG VALUE 0.
       01 SD-BITS USAGE BINARY-DOUBLE UNSIGNED.
       01 SD-VALUE REDEFINES SD-BITS USAGE COMP-2.
       PROCEDURE DIVISION.
           ACCEPT REFPATH FROM COMMAND-LINE
           PERFORM CHECK-EXAMPLE
           PERFORM CHECK-TABLE
           PERFORM CHECK-BAD-STD-DEV
           PERFORM CHECK-NEAR-LIMIT
           PERFORM CHECK-OUTSIDE-RANGE
           PERFORM CHECK-UNAVAILABLE-TEXT
           DISPLAY "COBOL uncertain ok (" ROWS " table rows)"
           STOP RUN.

      * The plain call first; then the same call with one measured
      * number: value 373.15, std_dev 0.5.
       CHECK-EXAMPLE.
           MOVE 373.15 TO RM-IN-VALUE-U (1)
           PERFORM CALL-SURFACE-PLAIN
           PERFORM MUST-BE-OK
           MOVE 0.5 TO RM-IN-STD-DEV-U (1)
           PERFORM CALL-SURFACE-U
           PERFORM MUST-BE-OK
           MOVE RM-OUT-VALUE-U (1) TO UVAL
           IF UVAL-BITS NOT = PLAIN-BITS
              DISPLAY "value bits differ from the plain call"
              STOP RUN RETURNING 1
           END-IF
           IF RM-OUT-STD-DEV-U (1) NOT > 0 OR RM-OUT-NOTE-U (1) NOT = 0
              DISPLAY "std_dev or note wrong"
              STOP RUN RETURNING 1
           END-IF
           DISPLAY "plain " PLAIN " uncertain " RM-OUT-VALUE-U (1)
                " +/- " RM-OUT-STD-DEV-U (1).

       CALL-SURFACE-PLAIN.
           CALL STATIC "rm_steam_surface_tension"
                USING BY VALUE RM-IN-VALUE-U (1)
                BY REFERENCE PLAIN
                BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC.

       CALL-SURFACE-U.
           CALL STATIC "rm_steam_surface_tension_propagate"
                USING BY REFERENCE RM-IN-VALUE-U (1)
                BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE 0
                BY REFERENCE RM-OUT-VALUE-U (1)
                BY REFERENCE RM-OUT-STD-DEV-U (1)
                BY REFERENCE RM-OUT-NOTE-U (1)
                BY REFERENCE RM-GRAD-U (1)
                BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC.

       CALL-PRESSURE-PLAIN.
           CALL STATIC "rm_steam_saturation_pressure"
                USING BY VALUE RM-IN-VALUE-U (1)
                BY REFERENCE PLAIN
                BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC.

       CALL-PRESSURE-U.
           CALL STATIC "rm_steam_saturation_pressure_propagate"
                USING BY REFERENCE RM-IN-VALUE-U (1)
                BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE 0
                BY REFERENCE RM-OUT-VALUE-U (1)
                BY REFERENCE RM-OUT-STD-DEV-U (1)
                BY REFERENCE RM-OUT-NOTE-U (1)
                BY REFERENCE RM-GRAD-U (1)
                BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC.

       CALL-TEMPERATURE-PLAIN.
           CALL STATIC "rm_steam_saturation_temperature"
                USING BY VALUE RM-IN-VALUE-U (1)
                BY REFERENCE PLAIN
                BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC.

       CALL-TEMPERATURE-U.
           CALL STATIC "rm_steam_saturation_temperature_propagate"
                USING BY REFERENCE RM-IN-VALUE-U (1)
                BY REFERENCE RM-IN-STD-DEV-U (1) BY VALUE 0
                BY REFERENCE RM-OUT-VALUE-U (1)
                BY REFERENCE RM-OUT-STD-DEV-U (1)
                BY REFERENCE RM-OUT-NOTE-U (1)
                BY REFERENCE RM-GRAD-U (1)
                BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC.

       MUST-BE-OK.
           IF RC NOT = 0
              DISPLAY "unexpected status " RC
              STOP RUN RETURNING 1
           END-IF.

      * Every one-input row of the table for the three functions.
       CHECK-TABLE.
           OPEN INPUT REF
           PERFORM UNTIL EOF-FLAG = "Y"
              READ REF
                 AT END MOVE "Y" TO EOF-FLAG
                 NOT AT END PERFORM TABLE-ROW
              END-READ
           END-PERFORM
           CLOSE REF
           IF ROWS = 0
              DISPLAY "no table rows"
              STOP RUN RETURNING 1
           END-IF.

       TABLE-ROW.
           UNSTRING REF-LINE DELIMITED BY X"09" INTO
                FNAME SINP SIDX SVAL SGRAD
           IF FNAME = "surface_tension" OR "saturation_pressure"
              OR "saturation_temperature"
              COMPUTE RM-IN-VALUE-U (1) = FUNCTION NUMVAL-F(SINP)
              MOVE 1.0 TO RM-IN-STD-DEV-U (1)
              EVALUATE FNAME
                WHEN "surface_tension"
                   PERFORM CALL-SURFACE-PLAIN
                   PERFORM MUST-BE-OK
                   PERFORM CALL-SURFACE-U
                WHEN "saturation_pressure"
                   PERFORM CALL-PRESSURE-PLAIN
                   PERFORM MUST-BE-OK
                   PERFORM CALL-PRESSURE-U
                WHEN OTHER
                   PERFORM CALL-TEMPERATURE-PLAIN
                   PERFORM MUST-BE-OK
                   PERFORM CALL-TEMPERATURE-U
              END-EVALUATE
              PERFORM MUST-BE-OK
              COMPUTE REFV = FUNCTION NUMVAL-F(SVAL)
              COMPUTE REFG = FUNCTION NUMVAL-F(SGRAD)
              PERFORM COMPARE-ROW
              ADD 1 TO ROWS
           END-IF.

       COMPARE-ROW.
           MOVE RM-OUT-VALUE-U (1) TO UVAL
           IF UVAL-BITS NOT = PLAIN-BITS
              DISPLAY FNAME " value bits differ from the plain call"
              STOP RUN RETURNING 1
           END-IF
           COMPUTE DIFF = FUNCTION ABS(UVAL - REFV)
           COMPUTE TOL = 1.0E-9 * FUNCTION ABS(REFV)
           IF DIFF > TOL
              DISPLAY FNAME " " SINP " value differs from the table"
              STOP RUN RETURNING 1
           END-IF
           COMPUTE DIFF = FUNCTION ABS(RM-GRAD-U (1) - REFG)
           COMPUTE TOL = 1.0E-9 * FUNCTION ABS(REFG)
           IF DIFF > TOL
              DISPLAY FNAME " " SINP " gradient differs from the table"
              STOP RUN RETURNING 1
           END-IF
           COMPUTE ABSG = FUNCTION ABS(REFG)
           COMPUTE DIFF = FUNCTION ABS(RM-OUT-STD-DEV-U (1) - ABSG)
           IF DIFF > TOL
              DISPLAY FNAME " " SINP " std_dev differs from the table"
              STOP RUN RETURNING 1
           END-IF.

      * Negative, infinite and NaN std_dev (set by their bit patterns):
      * an error status that names std_dev (the detail text names it).
       CHECK-BAD-STD-DEV.
           MOVE 400.0 TO RM-IN-VALUE-U (1)
           MOVE -1.0 TO RM-IN-STD-DEV-U (1)
           PERFORM BAD-ONE
           MOVE 9218868437227405312 TO SD-BITS
           MOVE SD-VALUE TO RM-IN-STD-DEV-U (1)
           PERFORM BAD-ONE
           MOVE 9221120237041090560 TO SD-BITS
           MOVE SD-VALUE TO RM-IN-STD-DEV-U (1)
           PERFORM BAD-ONE.

       BAD-ONE.
           PERFORM CALL-SURFACE-U
           IF RC = 0
              DISPLAY "bad std_dev gave status 0"
              STOP RUN RETURNING 1
           END-IF
           MOVE 0 TO RM-NOTE-LEN-U
           INSPECT RM-DETAIL-REASON TALLYING RM-NOTE-LEN-U FOR ALL
                "std_dev"
           IF RM-NOTE-LEN-U = 0
              DISPLAY "error text does not name std_dev: "
                   RM-DETAIL-REASON
              STOP RUN RETURNING 1
           END-IF.

      * 640 K with std_dev 5: 2 std_dev leave the range of t.
       CHECK-NEAR-LIMIT.
           MOVE 640.0 TO RM-IN-VALUE-U (1)
           MOVE 5.0 TO RM-IN-STD-DEV-U (1)
           PERFORM CALL-SURFACE-U
           PERFORM MUST-BE-OK
           IF RM-OUT-NOTE-U (1) = 0 OR RM-OUT-STD-DEV-U (1) NOT > 0
              DISPLAY "near_limit note or result missing"
              STOP RUN RETURNING 1
           END-IF
           PERFORM READ-NOTE
           IF RM-NOTE-KIND-U NOT = 1 OR RM-NOTE-INPUT-U NOT = 1
              DISPLAY "near_limit note wrong"
              STOP RUN RETURNING 1
           END-IF
           IF RM-NOTE-TEXT-U (1:RM-NOTE-LEN-U) NOT = "near_limit: t"
              DISPLAY "near_limit text wrong: " RM-NOTE-LEN-U " "
                   RM-NOTE-TEXT-U (1:RM-NOTE-LEN-U)
              STOP RUN RETURNING 1
           END-IF
           DISPLAY RM-NOTE-TEXT-U (1:RM-NOTE-LEN-U).

      * Split the note field of output 1 and read its text.
       READ-NOTE.
           COMPUTE RM-NOTE-KIND-U = FUNCTION MOD(RM-OUT-NOTE-U (1), 256)
           COMPUTE RM-NOTE-INPUT-U = RM-OUT-NOTE-U (1) / 256
           CALL STATIC "rm_steam_note_text"
                USING BY VALUE RM-OUT-NOTE-U (1)
                RETURNING RM-NOTE-PTR-U
           SET ADDRESS OF RM-NOTE-TEXT-U TO RM-NOTE-PTR-U
           MOVE 0 TO RM-NOTE-LEN-U
           INSPECT RM-NOTE-TEXT-U TALLYING RM-NOTE-LEN-U FOR
                CHARACTERS BEFORE INITIAL X"00".

      * A nominal value outside the range is an error, as in the plain
      * call.
       CHECK-OUTSIDE-RANGE.
           MOVE 700.0 TO RM-IN-VALUE-U (1)
           MOVE 0.0 TO RM-IN-STD-DEV-U (1)
           PERFORM CALL-SURFACE-U
           IF RC = 0
              DISPLAY "outside range gave status 0"
              STOP RUN RETURNING 1
           END-IF.

      * The text of an unavailable note: kind 2, input 1.
       CHECK-UNAVAILABLE-TEXT.
           MOVE 258 TO RM-OUT-NOTE-U (1)
           PERFORM READ-NOTE
           IF RM-NOTE-KIND-U NOT = 2
              OR RM-NOTE-TEXT-U (1:13) NOT = "unavailable: "
              DISPLAY "unavailable text wrong"
              STOP RUN RETURNING 1
           END-IF
           DISPLAY RM-NOTE-TEXT-U (1:RM-NOTE-LEN-U).
