      * Calls the 23 C functions that the COBOL folder did not test
      * before, through CALL STATIC. Command line:
      *   FUNC A1 A2 MODE IDX EXPECTED SCALE K
      * A1, A2, EXPECTED and SCALE are the bit patterns of doubles as
      * unsigned decimals; K and IDX are plain integers. MODE T: the
      * result IDX (a state field 1 to 10, or an array element) must
      * satisfy |y - o| <= K * eps * SCALE, the bound of the Rust
      * tests. MODE E: the call must return a status other than 0.
      * State fields: 1 P, 2 T, 3 RHO, 4 V, 5 U, 6 H, 7 S, 8 CP, 9 CV,
      * 10 W. A callback error never crosses the call: only the status.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MISSING.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       COPY RMSTATE.
       01 CMD PIC X(300).
       01 FUNC PIC X(8).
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
             WHEN "B23P"
               CALL STATIC "rm_steam_b23_pressure"
                    USING BY VALUE A1 BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "B23T"
               CALL STATIC "rm_steam_b23_temperature"
                    USING BY VALUE A1 BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "VISC"
               CALL STATIC "rm_steam_viscosity"
                    USING BY VALUE A1 BY VALUE A2 BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "TCB"
               CALL STATIC "rm_steam_thermal_conductivity_background"
                    USING BY VALUE A1 BY VALUE A2 BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "PSLO"
               CALL STATIC "rm_steam_saturation_pressure_slope"
                    USING BY VALUE A1 BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "TSLO"
               CALL STATIC "rm_steam_saturation_temperature_slope"
                    USING BY VALUE A1 BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "VAPH"
               CALL STATIC "rm_steam_vaporization_enthalpy"
                    USING BY VALUE A1 BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "QPH"
               CALL STATIC "rm_steam_quality_ph"
                    USING BY VALUE A1 BY VALUE A2 BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "QPS"
               CALL STATIC "rm_steam_quality_ps"
                    USING BY VALUE A1 BY VALUE A2 BY REFERENCE OUT1
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "REGOF"
               CALL STATIC "rm_steam_region_of"
                    USING BY VALUE A1 BY VALUE A2 BY REFERENCE RI
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
               MOVE RI TO OUT1
             WHEN "SPT"
               CALL STATIC "rm_steam_state_pt"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "SPH"
               CALL STATIC "rm_steam_state_ph"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "SPS"
               CALL STATIC "rm_steam_state_ps"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "SATL"
               CALL STATIC "rm_steam_saturated_liquid"
                    USING BY VALUE A1 BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "SATV"
               CALL STATIC "rm_steam_saturated_vapor"
                    USING BY VALUE A1 BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "SL3"
               CALL STATIC "rm_steam_saturated_liquid_region3"
                    USING BY VALUE A1 BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "SV3"
               CALL STATIC "rm_steam_saturated_vapor_region3"
                    USING BY VALUE A1 BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "R3PT"
               CALL STATIC "rm_steam_region3_pt"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "R5PH"
               CALL STATIC "rm_steam_region5_ph"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "R5PS"
               CALL STATIC "rm_steam_region5_ps"
                    USING BY VALUE A1 BY VALUE A2
                    BY REFERENCE RM-STEAM-STATE
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
             WHEN "TCPT"
               CALL STATIC "rm_steam_thermal_coefficients_pt"
                    USING BY VALUE A1 BY VALUE A2 BY REFERENCE ARR
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
               MOVE ARR-V (IDX) TO OUT1
             WHEN "R5TC"
               CALL STATIC "rm_steam_region5_thermal_coefficients"
                    USING BY VALUE A1 BY VALUE A2 BY REFERENCE ARR
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
               MOVE ARR-V (IDX) TO OUT1
             WHEN "WPX"
               CALL STATIC "rm_steam_wet_properties_px"
                    USING BY VALUE A1 BY VALUE A2 BY REFERENCE ARR
                    BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC
               MOVE ARR-V (IDX) TO OUT1
             WHEN OTHER
               DISPLAY "FAIL unknown function " FUNC
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-EVALUATE
           IF FUNC (1:1) = "S" AND FUNC NOT = "SL3 " AND RC = 0
              OR FUNC = "SL3" OR FUNC = "SV3" OR FUNC = "R3PT"
              OR FUNC = "R5PH" OR FUNC = "R5PS"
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
