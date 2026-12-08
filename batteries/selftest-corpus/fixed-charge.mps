NAME fixed-charge
ROWS
 N cost
 L link1
 L link2
 L link3
 G demand
COLUMNS
 flow1 cost 3
 flow1 link1 1
 flow1 demand 1
 flow2 cost 2
 flow2 link2 1
 flow2 demand 1
 flow3 cost 4
 flow3 link3 1
 flow3 demand 1
 MARKER 'MARKER' 'INTORG'
 open1 cost 20
 open1 link1 -40
 open2 cost 30
 open2 link2 -40
 open3 cost 10
 open3 link3 -40
 MARKER 'MARKER' 'INTEND'
RHS
 RHS demand 50.5
BOUNDS
 LO BND flow1 0
 UP BND flow1 40
 LO BND flow2 0
 UP BND flow2 40
 LO BND flow3 0
 UP BND flow3 40
 LO BND open1 0
 UP BND open1 1
 LO BND open2 0
 UP BND open2 1
 LO BND open3 0
 UP BND open3 1
ENDATA
