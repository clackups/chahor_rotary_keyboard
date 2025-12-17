cmake_minimum_required(VERSION 3.16)

set(SUPPORTED_TARGETS esp32s3)
include($ENV{IDF_PATH}/tools/cmake/project.cmake)
idf_build_set_property(MINIMAL_BUILD ON)
project(usb_host_hid_bridge)
