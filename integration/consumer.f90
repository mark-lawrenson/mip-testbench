program consumer
  use iso_c_binding
  use highs_fortran_api
  implicit none
  type(c_ptr) :: h
  integer(c_int) :: threads
  character(len=4096) :: file, arg
  call get_command_argument(1, file)
  call get_environment_variable('MT_INTEGRATION_THREADS', arg)
  read(arg,*) threads
  h = Highs_create()
  if (Highs_setIntOptionValue(h, 'threads'//c_null_char, threads) /= 0) error stop 1
  if (Highs_readModel(h, trim(file)//c_null_char) /= 0) error stop 2
  if (Highs_run(h) /= 0) error stop 3
  if (Highs_getModelStatus(h) /= 7) error stop 4
  if (.not. (abs(Highs_getObjectiveValue(h)-65d0) <= 1d-6)) error stop 5
  call Highs_destroy(h)
  print *, 'Fortran optimum 65'
end program
