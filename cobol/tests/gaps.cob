      * Replay state-pair and ionization reference data.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GAPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       COPY RMSTATE.
       01 VERSION-PTR USAGE POINTER.
       01 VERSION-TEXT PIC X(80) BASED.
       01 CMD PIC X(300).
       01 FUNC PIC X(40).
       01 S1 PIC X(40).
       01 S2 PIC X(40).
       01 MD PIC X.
       01 SIDX PIC X(8).
       01 SEXP PIC X(40).
       01 SSCALE PIC X(40).
       01 SK PIC X(20).
       01 I1 USAGE BINARY-DOUBLE UNSIGNED.
       01 A1 REDEFINES I1 USAGE COMP-2.
       01 I2 USAGE BINARY-DOUBLE UNSIGNED.
       01 A2 REDEFINES I2 USAGE COMP-2.
       01 IE USAGE BINARY-DOUBLE UNSIGNED.
       01 EXPV REDEFINES IE USAGE COMP-2.
       01 IS1 USAGE BINARY-DOUBLE UNSIGNED.
       01 SCALE-V REDEFINES IS1 USAGE COMP-2.
       01 KV USAGE COMP-2.
       01 IDX USAGE BINARY-LONG.
       01 RC USAGE BINARY-LONG.
       01 RI USAGE BINARY-LONG.
       01 OUT1 USAGE COMP-2.
       01 ARR.
           05 ARR-V USAGE COMP-2 OCCURS 4 TIMES.
       01 DIFF USAGE COMP-2.
       01 TOL USAGE COMP-2.
       PROCEDURE DIVISION.
           ACCEPT CMD FROM COMMAND-LINE
           UNSTRING CMD DELIMITED BY ALL SPACE INTO
                FUNC S1 S2 MD SIDX SEXP SSCALE SK
           COMPUTE I1 = FUNCTION NUMVAL(S1)
           COMPUTE I2 = FUNCTION NUMVAL(S2)
           COMPUTE IE = FUNCTION NUMVAL(SEXP)
           COMPUTE IS1 = FUNCTION NUMVAL(SSCALE)
           COMPUTE KV = FUNCTION NUMVAL(SK)
           COMPUTE IDX = FUNCTION NUMVAL(SIDX)
           MOVE 0 TO OUT1
           EVALUATE FUNC
             WHEN "state_px"
               CALL STATIC "rm_steam_state_px"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "state_tx"
               CALL STATIC "rm_steam_state_tx"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "state_ts"
               CALL STATIC "rm_steam_state_ts"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "state_tv"
               CALL STATIC "rm_steam_state_tv"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "state_trho"
               CALL STATIC "rm_steam_state_trho"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "state_pv"
               CALL STATIC "rm_steam_state_pv"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "state_hs"
               CALL STATIC "rm_steam_state_hs"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "ionization_pkw"
               CALL STATIC "rm_steam_ionization_pkw"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "ionization_pkw_pt"
               CALL STATIC "rm_steam_ionization_pkw_pt"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "ionization_pkw_saturated_liquid"
               CALL STATIC "rm_steam_ionization_pkw_saturated_liquid"
                    USING BY VALUE A1
                    BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "neutral_ph"
               CALL STATIC "rm_steam_neutral_ph"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "pressures_ts"
               CALL STATIC "rm_steam_pressures_ts"
                    USING BY VALUE A1 BY VALUE A2 BY REFERENCE ARR
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
               MOVE ARR-V (IDX) TO OUT1
             WHEN "property"
               CALL STATIC "rm_steam_property"
                    USING BY VALUE 5 BY VALUE 1 BY VALUE A1
                    BY VALUE 0 BY VALUE A2 BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "property_text"
               CALL STATIC "rm_steam_property_text"
                    USING BY REFERENCE Z"D" BY REFERENCE Z"P"
                    BY VALUE A1 BY REFERENCE Z"T" BY VALUE A2
                    BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN OTHER
               DISPLAY "FAIL unknown function " FUNC
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-EVALUATE
           IF RC = 0 AND (
              FUNC = "state_px"
              OR FUNC = "state_tx"
              OR FUNC = "state_ts"
              OR FUNC = "state_tv"
              OR FUNC = "state_trho"
              OR FUNC = "state_pv"
              OR FUNC = "state_hs")
             EVALUATE IDX
               WHEN 1 MOVE RM-STATE-P TO OUT1
               WHEN 2 MOVE RM-STATE-T TO OUT1
               WHEN 3 MOVE RM-STATE-RHO TO OUT1
               WHEN 4 MOVE RM-STATE-V TO OUT1
               WHEN 5 MOVE RM-STATE-U TO OUT1
               WHEN 6 MOVE RM-STATE-H TO OUT1
               WHEN 7 MOVE RM-STATE-S TO OUT1
               WHEN 8 MOVE RM-STATE-CP TO OUT1
               WHEN 9 MOVE RM-STATE-CV TO OUT1
               WHEN 10 MOVE RM-STATE-W TO OUT1
             END-EVALUATE
           END-IF
           IF MD = "E"
             IF RC = 0
               DISPLAY "FAIL " FUNC " accepted invalid input"
               MOVE 1 TO RETURN-CODE
             ELSE
               DISPLAY "PASS " FUNC " status " RC
             END-IF
           ELSE
             COMPUTE DIFF = FUNCTION ABS(OUT1 - EXPV)
             COMPUTE TOL = KV * 2.220446049250313E-16 * SCALE-V
             IF RC = 0 AND DIFF <= TOL
               DISPLAY "PASS " FUNC " " IDX " " OUT1
             ELSE
               DISPLAY "FAIL " FUNC " " IDX " rc " RC " " OUT1
                       " expected " EXPV
               MOVE 1 TO RETURN-CODE
             END-IF
           END-IF
           STOP RUN.
