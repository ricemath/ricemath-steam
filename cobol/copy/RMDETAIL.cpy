      * rm_steam_error_detail: 208 bytes, same layout as the C struct.
       01  RM-STEAM-ERROR-DETAIL.
           05  RM-DETAIL-CODE           USAGE BINARY-LONG.
           05  RM-DETAIL-SET            USAGE BINARY-LONG UNSIGNED.
           05  RM-DETAIL-EXPECTED       USAGE BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-FOUND          USAGE BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-INDEX          USAGE BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-EXPECTED-VALUE USAGE COMP-2.
           05  RM-DETAIL-FOUND-VALUE    USAGE COMP-2.
           05  RM-DETAIL-FIELD          PIC X(32).
           05  RM-DETAIL-REASON         PIC X(128).
