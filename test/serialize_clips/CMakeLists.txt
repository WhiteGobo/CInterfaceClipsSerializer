set(basename "CInterfaceClipsSerializer::serialize_clips::")

foreach(x IN ITEMS "00" "01" "02" "03")
	set(testname "${basename}test${x}")
	add_test(NAME ${testname}
		COMMAND CInterfaceClipsSerializer_serialize_clips
		ARGS
		"--input" "${CMAKE_CURRENT_SOURCE_DIR}/test${x}.ttl"
	)
	set_property(TEST "${testname}" PROPERTY LABELS "CInterfaceClipsSerializer")
endforeach()

