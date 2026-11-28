# goal: 
- photovoltaic powered (+battery) weather station measuring hum. temp. atm. press.

## details:
- it sends data to always listening server (sever is not part of this plan) 
- it sends data (json payload) sparsely using deep sleep mode in between (~1min frequency)
- server will be in ~1km distance 
- local user interaction of final device is solely a eink screen updating on touching a simple button.

## board:
- rust based using `embassy` framework (no RTOS)
- firmware update must be possible over the air
- debugging interface 
- plan everything cost sensitive

## casing:
- waterproof, 3D-printable, plastik
- transparent window for the eink display
- mounting: single universal metric thread on one side

## BoM/ordering:
- prioritze big austrian/european online sellers 

# results:
- BoM of items on the board
- schematic of the board 
- layout of the board
- software for the board
- 3D files of the casing
- shopping list for the BoM
