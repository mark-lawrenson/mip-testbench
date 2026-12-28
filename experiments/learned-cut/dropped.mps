NAME dropped
* x = 50000000000, y = 75000000000, q = 5, w = p = u = 0 is an exact point
* HiGHS leaves the 1e-10 out in its first solve. Then every row cancels exactly along (2, 3)
ROWS
 N obj
 E A
 E Z
 E C
COLUMNS
 M0 'MARKER' 'INTORG'
 x A 300000000
 x Z -0.0000000001
 x C 21
 y A -200000000
 y C -14
 w C 5
 p obj 1
 p A 3
 M1 'MARKER' 'INTEND'
 q A 1
 q Z 1
 u obj 1
 u A 1
RHS
 RHS A 5
BOUNDS
 FR BND x
 FR BND y
 UP BND w 3
 UP BND p 1
 FR BND q
 UP BND u 1
ENDATA
