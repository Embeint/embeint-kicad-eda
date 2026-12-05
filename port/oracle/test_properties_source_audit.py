# SPDX-License-Identifier: GPL-3.0-or-later
"""Structural negative controls only; synthetic commands are never parity evidence."""
import tempfile
import unittest
from pathlib import Path
from unittest import mock
import audit
class SourceAudit(unittest.TestCase):
 def setUp(self):
  self.source=Path('/source');self.overlay=Path('/overlay')
  self.commands=[dict(file=str(self.source/p),arguments=['CMakeFiles/properties-reference.dir/x.o']) for p in ['common/properties/property_mgr.cpp','common/properties/std_optional_variants.cpp','common/properties/wx_any_utils.cpp','common/kiid.cpp']]
  self.links=[]
  for exe in ['kicad-oracle','oracle-dispatch-test']:
   self.commands.append(dict(file=str(self.overlay/'shims/properties_source_p002.cpp'),arguments=[f'CMakeFiles/{exe}.dir/x.o']))
   self.links.append(f'c++ shims/kimath_src_shape_line_chain_p001.cpp.o shims/properties_source_p002.cpp.o CMakeFiles/{exe}.dir/shims/common_io_p001.cpp.o CMakeFiles/{exe}.dir/shims/kimath_include_geometry_p006.cpp.o CMakeFiles/{exe}.dir/shims/preview_items_pure_p001.cpp.o -o {exe} libproperties-reference.a libproperties-reference.a')
 def check(self):
  with mock.patch.object(Path,'read_text',return_value='fixture adapter'):
   audit.check_properties_source(self.commands,self.links,self.source,self.overlay)
 def test_single_archive_both_last_adapters(self):self.check()
 def test_duplicate_native_body_is_refused(self):
  self.commands.append(self.commands[0])
  with self.assertRaisesRegex(ValueError,'compile once'):self.check()
 def test_missing_dispatch_adapter_is_refused(self):
  self.commands.pop()
  with self.assertRaisesRegex(ValueError,'missing/duplicated'):self.check()
 def test_adapter_link_order_is_enforced(self):
  self.links[0]=self.links[0].replace('shims/kimath_src_shape_line_chain_p001.cpp.o shims/properties_source_p002.cpp.o','shims/properties_source_p002.cpp.o shims/kimath_src_shape_line_chain_p001.cpp.o')
  with self.assertRaisesRegex(ValueError,'follow accepted'):self.check()
 def test_missing_integrated_adapter_is_refused(self):
  self.links[0]=self.links[0].replace('CMakeFiles/kicad-oracle.dir/shims/common_io_p001.cpp.o ', '')
  with self.assertRaisesRegex(ValueError,'precede the integrated'):self.check()
 def test_unknown_following_adapter_is_refused(self):
  self.links[0]=self.links[0].replace('common_io_p001.cpp.o', 'unrecognized.cpp.o')
  with self.assertRaisesRegex(ValueError,'precede the integrated'):self.check()
 def test_missing_final_adapter_is_refused(self):
  self.links[0]=self.links[0].replace('CMakeFiles/kicad-oracle.dir/shims/preview_items_pure_p001.cpp.o ', '')
  with self.assertRaisesRegex(ValueError,'precede the integrated'):self.check()
 def test_reversed_integrated_adapters_are_refused(self):
  self.links[0]=self.links[0].replace('common_io_p001.cpp.o', 'swap.cpp.o').replace('preview_items_pure_p001.cpp.o', 'common_io_p001.cpp.o').replace('swap.cpp.o', 'preview_items_pure_p001.cpp.o')
  with self.assertRaisesRegex(ValueError,'precede the integrated'):self.check()
 def test_missing_geometry_follower_is_refused(self):
  self.links[0]=self.links[0].replace('CMakeFiles/kicad-oracle.dir/shims/kimath_include_geometry_p006.cpp.o ', '')
  with self.assertRaisesRegex(ValueError,'precede the integrated'):self.check()
 def test_reversed_geometry_and_preview_is_refused(self):
  self.links[0]=self.links[0].replace('kimath_include_geometry_p006.cpp.o', 'swap.cpp.o').replace('preview_items_pure_p001.cpp.o', 'kimath_include_geometry_p006.cpp.o').replace('swap.cpp.o', 'preview_items_pure_p001.cpp.o')
  with self.assertRaisesRegex(ValueError,'precede the integrated'):self.check()
 def test_second_archive_link_is_refused(self):
  self.links[1]+=' libproperties-reference.a'
  with self.assertRaisesRegex(ValueError,'one genuine archive'):self.check()
if __name__=='__main__':unittest.main()
