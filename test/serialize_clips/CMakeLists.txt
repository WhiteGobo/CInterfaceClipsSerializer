set(basename "CInterfaceClipsSerializer::serialize_clips::")
set(testname "${basename}test00")
add_test(NAME ${testname}
	COMMAND CInterfaceClipsSerializer_serialize_clips
	ARGS
	"--input" "${CMAKE_CURRENT_SOURCE_DIR}/test00.ttl"
)
set_property(TEST "${testname}" PROPERTY LABELS "CInterfaceClipsSerializer")

set(testname "${basename}test01")
add_test(NAME ${testname}
	COMMAND CInterfaceClipsSerializer_serialize_clips
	ARGS
	"--input" "${CMAKE_CURRENT_SOURCE_DIR}/test01.ttl"
)
set_property(TEST "${testname}" PROPERTY LABELS "CInterfaceClipsSerializer")
