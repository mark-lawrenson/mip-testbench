NAME farchain
ROWS
 N obj
 E r1
 E r2
 E r3
COLUMNS
    M1        'MARKER'                 'INTORG'
    x         r1        -1.0           r3        3.0
    y         r3        -2.0
    z         obj       1.0            r3        2.7
    M2        'MARKER'                 'INTEND'
    v         r1        67108864.0     r2        -1.0
    w         r2        67108864.0     r3        1.0
RHS
    RHS       r3        2.95
BOUNDS
 FR BND       x
 FR BND       y
 LO BND       z         0
 UP BND       z         3
 FR BND       v
 FR BND       w
ENDATA
